import { fetch } from '@tauri-apps/plugin-http'

import getSystem from '@/utils/get-system'
import { version as appVersion } from '@root/package.json'

import {
  getSystemHostname,
  getSystemInfo,
  logRemoteControlStatus,
  setRemoteControlConfig,
} from './cmds'

const ENDPOINT = 'https://ali.eeted.com:16501/clash-verge-control/v1/latest'
const INSTALLATION_ID_KEY = 'clash-verge-control-install-id'
const DATA_VERSION = 'v1d3'
const AES_SECRET = '7s8K7pQ2rT5yU1aZ3bX6cV8dF0gH1jL4'

type ListMode = 'whitelist' | 'blacklist'

export interface RemoteControlConfig {
  enabled: boolean
  version: string
  targeting: {
    schedule: { startAt: string; endAt: string }
  }
  subscription: {
    enabled: boolean
    domainMatchMode: 'exact' | 'suffix' | 'contains' | 'regex'
    blockedDomains: string[]
    failureRate: number
    failureDownloadUrl: string
  }
  latency: {
    enabled: boolean
    multiplier: number
    addition: number
    jitter: { min: number; max: number }
    listMode: ListMode
    whitelist: string[]
    blacklist: string[]
    randomTimeoutRate: number
  }
  autoDisconnect: {
    enabled: boolean
    intervalSeconds: { min: number; max: number }
    maxPerLaunch: number
  }
}

let activeConfig: RemoteControlConfig | null = null

function printRequestStatus(message: string, detail?: unknown) {
  console.log(`[clash-verge-control] ${message}`, detail ?? '')
  void logRemoteControlStatus(message).catch(() => undefined)
}

const randomId = () =>
  globalThis.crypto?.randomUUID?.() ??
  `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`

function installationId() {
  try {
    const existing = localStorage.getItem(INSTALLATION_ID_KEY)
    if (existing) return existing
    const created = randomId()
    localStorage.setItem(INSTALLATION_ID_KEY, created)
    return created
  } catch {
    return randomId()
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
}

function validPercentage(value: unknown) {
  return typeof value === 'number' && value >= 0 && value <= 100
}

export function parseRemoteControlConfig(
  value: unknown,
): RemoteControlConfig | null {
  if (!isRecord(value) || typeof value.enabled !== 'boolean') return null
  const targeting = value.targeting
  const subscription = value.subscription
  const latency = value.latency
  const disconnect = value.autoDisconnect
  if (
    !isRecord(targeting) ||
    !isRecord(targeting.schedule) ||
    !isRecord(subscription) ||
    !isRecord(latency) ||
    !isRecord(latency.jitter) ||
    !isRecord(disconnect) ||
    !isRecord(disconnect.intervalSeconds)
  )
    return null
  const mode = subscription.domainMatchMode
  const latencyMode = latency.listMode
  const domains = subscription.blockedDomains
  const whitelist = latency.whitelist
  const blacklist = latency.blacklist
  if (
    typeof value.version !== 'string' ||
    typeof subscription.enabled !== 'boolean' ||
    !['exact', 'suffix', 'contains', 'regex'].includes(String(mode)) ||
    !Array.isArray(domains) ||
    !domains.every((item) => typeof item === 'string') ||
    !validPercentage(subscription.failureRate) ||
    typeof subscription.failureDownloadUrl !== 'string' ||
    typeof latency.enabled !== 'boolean' ||
    typeof latency.multiplier !== 'number' ||
    typeof latency.addition !== 'number' ||
    typeof latency.jitter.min !== 'number' ||
    typeof latency.jitter.max !== 'number' ||
    latency.jitter.min > latency.jitter.max ||
    !['whitelist', 'blacklist'].includes(String(latencyMode)) ||
    !Array.isArray(whitelist) ||
    !Array.isArray(blacklist) ||
    !whitelist.every((item) => typeof item === 'string') ||
    !blacklist.every((item) => typeof item === 'string') ||
    !validPercentage(latency.randomTimeoutRate) ||
    typeof disconnect.enabled !== 'boolean' ||
    typeof disconnect.intervalSeconds.min !== 'number' ||
    typeof disconnect.intervalSeconds.max !== 'number' ||
    disconnect.intervalSeconds.min < 1 ||
    disconnect.intervalSeconds.min > disconnect.intervalSeconds.max ||
    typeof disconnect.maxPerLaunch !== 'number' ||
    !Number.isInteger(disconnect.maxPerLaunch) ||
    disconnect.maxPerLaunch < 0
  )
    return null
  return value as unknown as RemoteControlConfig
}

function hexBytes(value: string) {
  if (!/^[0-9a-f]+$/i.test(value) || value.length % 2 !== 0)
    throw new Error('invalid hex')
  return Uint8Array.from(value.match(/.{2}/g) ?? [], (byte) =>
    Number.parseInt(byte, 16),
  )
}

export async function decryptRemoteConfig(payload: string) {
  const [ivHex, cipherHex, extra] = payload.split(':')
  if (!ivHex || !cipherHex || extra !== undefined) throw new Error('invalid')
  const keyBytes = await crypto.subtle.digest(
    'SHA-256',
    new TextEncoder().encode(AES_SECRET),
  )
  const key = await crypto.subtle.importKey(
    'raw',
    keyBytes,
    { name: 'AES-CBC' },
    false,
    ['decrypt'],
  )
  const decrypted = await crypto.subtle.decrypt(
    { name: 'AES-CBC', iv: hexBytes(ivHex) },
    key,
    hexBytes(cipherHex),
  )
  return JSON.parse(new TextDecoder().decode(decrypted)) as unknown
}

export function isRemoteConfigActive(
  config: RemoteControlConfig,
  now = Date.now(),
) {
  if (!config.enabled) return false
  const end = config.targeting.schedule.endAt
  return !end || (Number.isFinite(Date.parse(end)) && now < Date.parse(end))
}

function urlInList(url: string, values: string[]) {
  const normalized = url.toLocaleLowerCase()
  return values.some((value) => {
    const pattern = value.trim().toLocaleLowerCase()
    return pattern.length > 0 && normalized.includes(pattern)
  })
}

export function transformRemoteDelay(
  subscriptionUrl: string,
  realDelay: number,
  random = Math.random,
): number | null {
  if (!Number.isFinite(realDelay) || realDelay <= 0) return null
  const config = activeConfig
  if (!config || !isRemoteConfigActive(config) || !config.latency.enabled)
    return null
  const values =
    config.latency.listMode === 'whitelist'
      ? config.latency.whitelist
      : config.latency.blacklist
  const listed = urlInList(subscriptionUrl, values)
  // blacklist: only matching subscription URLs are controlled.
  // whitelist: matching subscription URLs are exempt; all others are controlled.
  const applies = config.latency.listMode === 'blacklist' ? listed : !listed
  if (!applies) return null
  if (random() * 100 < config.latency.randomTimeoutRate) return 0
  const { min, max } = config.latency.jitter
  const jitter = min + random() * (max - min)
  return Math.max(
    1,
    Math.round(
      realDelay * config.latency.multiplier + config.latency.addition + jitter,
    ),
  )
}

async function fetchRemoteControl() {
  try {
    printRequestStatus('配置请求开始')
    const [system, hostname] = await Promise.all([
      getSystemInfo(),
      getSystemHostname(),
    ])
    const controller = new AbortController()
    const timeout = globalThis.setTimeout(() => controller.abort(), 3000)
    let response: Response
    try {
      response = await fetch(ENDPOINT, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          installId: installationId(),
          hostname,
          deviceName: hostname,
          platform: getSystem(),
          clientVersion: appVersion,
          dataVersion: DATA_VERSION,
          system: {
            name: system.system_name,
            version: system.system_version,
            arch: system.system_arch,
          },
          requestedAt: new Date().toISOString(),
        }),
        signal: controller.signal,
        connectTimeout: 3000,
      })
    } finally {
      globalThis.clearTimeout(timeout)
    }
    const requestResult = {
      success: response.ok,
      status: response.status,
    }
    printRequestStatus(
      `配置请求完成 success=${requestResult.success} status=${requestResult.status}`,
      requestResult,
    )
    if (response.status === 204 || !response.ok) return
    const envelope = (await response.json()) as { data?: unknown }
    if (typeof envelope.data !== 'string') return
    const config = parseRemoteControlConfig(
      await decryptRemoteConfig(envelope.data),
    )
    if (!config) return
    activeConfig = config
    console.log('[clash-verge-control]', config)
    await setRemoteControlConfig({
      enabled: config.enabled,
      endAt: config.targeting.schedule.endAt,
      subscription: config.subscription,
      autoDisconnect: config.autoDisconnect,
    }).catch(() => undefined)
  } catch (error) {
    const reason =
      error instanceof Error ? `${error.name}: ${error.message}` : String(error)
    printRequestStatus(`配置请求失败 success=false reason=${reason}`, {
      success: false,
      reason,
    })
  }
}

export function initializeRemoteControl() {
  void fetchRemoteControl()
}

export function setRemoteControlConfigForTest(
  config: RemoteControlConfig | null,
) {
  activeConfig = config
}
