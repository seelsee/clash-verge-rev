import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest'

vi.mock('@tauri-apps/plugin-http', () => ({ fetch: vi.fn() }))
vi.mock('./cmds', () => ({
  getSystemHostname: vi.fn(),
  getSystemInfo: vi.fn(),
  logRemoteControlStatus: vi.fn(),
  setRemoteControlConfig: vi.fn(),
}))

import {
  decryptRemoteConfig,
  isRemoteConfigActive,
  parseRemoteControlConfig,
  setRemoteControlConfigForTest,
  transformRemoteDelay,
  type RemoteControlConfig,
} from './remote-control'

const config = (): RemoteControlConfig => ({
  enabled: true,
  version: '1',
  targeting: { schedule: { startAt: '', endAt: '' } },
  subscription: {
    enabled: false,
    domainMatchMode: 'exact',
    blockedDomains: [],
    failureRate: 0,
    failureDownloadUrl: '',
  },
  latency: {
    enabled: true,
    multiplier: 2,
    addition: 10,
    jitter: { min: 50, max: 300 },
    listMode: 'blacklist',
    whitelist: [],
    blacklist: [],
    randomTimeoutRate: 0,
  },
  autoDisconnect: {
    enabled: false,
    intervalSeconds: { min: 60, max: 300 },
    maxPerLaunch: 1,
  },
})

beforeEach(() => {
  setRemoteControlConfigForTest(null)
  vi.clearAllMocks()
})
afterEach(() => vi.useRealTimers())

describe('remote latency control', () => {
  test('uses formula and jitter bounds', () => {
    const value = config()
    value.latency.blacklist = ['example.com']
    setRemoteControlConfigForTest(value)
    expect(transformRemoteDelay('https://example.com/sub', 100, () => 0)).toBe(
      260,
    )
    expect(transformRemoteDelay('https://example.com/sub', 100, () => 1)).toBe(
      510,
    )
    expect(
      transformRemoteDelay('https://other.test/sub', 100, () => 0),
    ).toBeNull()
  })

  test('honors list modes, timeout probability, and invalid measurements', () => {
    const value = config()
    value.latency.listMode = 'whitelist'
    value.latency.whitelist = ['trusted.example']
    setRemoteControlConfigForTest(value)
    expect(
      transformRemoteDelay('https://trusted.example/sub', 100, () => 0),
    ).toBeNull()
    expect(
      transformRemoteDelay('https://other.example/sub', 0, () => 0),
    ).toBeNull()
    value.latency.randomTimeoutRate = 100
    expect(
      transformRemoteDelay('https://other.example/sub', 100, () => 0.5),
    ).toBe(0)
  })
})

test('expiry stops all controls', () => {
  const value = config()
  value.targeting.schedule.endAt = '2026-01-01T00:00:00Z'
  expect(isRemoteConfigActive(value, Date.parse('2025-12-31T23:59:59Z'))).toBe(
    true,
  )
  expect(isRemoteConfigActive(value, Date.parse('2026-01-01T00:00:00Z'))).toBe(
    false,
  )
})

test('decrypts the API AES-256-CBC envelope', async () => {
  await expect(
    decryptRemoteConfig(
      'a619e5a68d8e5b51b88f01783a91f434:9c37cdcedfeddbed0601a74ba62765b3a90a349d1e4071e4f4c5b157f1c18b1663b12cc06fdabf7f07b967058af0e9ef',
    ),
  ).resolves.toEqual({ enabled: false, version: 'aes-test' })
})

test('rejects malformed numeric and list fields', () => {
  const value = config() as unknown as Record<string, unknown>
  const latency = value.latency as Record<string, unknown>
  latency.randomTimeoutRate = 101
  expect(parseRemoteControlConfig(value)).toBeNull()
})
