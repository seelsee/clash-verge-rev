import { trackEvent } from '@aptabase/tauri'

type AnalyticsProperties = Record<string, string | number>

export const trackAnalyticsEvent = (
  name: string,
  properties?: AnalyticsProperties,
) => {
  void trackEvent(name, properties).catch((error) => {
    console.warn(`[analytics] Failed to track ${name}:`, error)
  })
}
