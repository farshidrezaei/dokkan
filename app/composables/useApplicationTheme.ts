import { ThemeMode } from '~/types/domain'
import {
  DEFAULT_RADIUS_TOKEN,
  type NeutralColorName,
  type PrimaryColorName,
  type RadiusTokenValue
} from '~/utils/themeCustomizer'

const PREFERENCES_STORAGE_KEY = 'dokkan-theme-preferences'

export function useApplicationTheme() {
  const colorMode = useColorMode()
  const appConfig = useAppConfig()
  const activeThemeMode = useState<ThemeMode>('dokkan-theme-mode', () => ThemeMode.Light)
  const primaryColor = useState<PrimaryColorName>('dokkan-primary-color', () => 'teal')
  const neutralColor = useState<NeutralColorName>('dokkan-neutral-color', () => 'slate')
  const radiusToken = useState<RadiusTokenValue>('dokkan-radius-token', () => DEFAULT_RADIUS_TOKEN)
  const hasLoadedStoredPreferences = useState<boolean>('dokkan-theme-loaded', () => false)

  function persistPreferences(): void {
    if (!import.meta.client) return
    localStorage.setItem(
      PREFERENCES_STORAGE_KEY,
      JSON.stringify({
        primary: primaryColor.value,
        neutral: neutralColor.value,
        radius: radiusToken.value
      })
    )
  }

  function syncMonochromePrimaryOverrides(): void {
    if (!import.meta.client) return
    const rootStyle = document.documentElement.style
    if (primaryColor.value === 'black') {
      const isDark = activeThemeMode.value === ThemeMode.Dark
      const monoPrimary = isDark ? 'var(--ui-color-neutral-50)' : 'var(--ui-color-neutral-900)'
      const monoHover = isDark ? 'var(--ui-color-neutral-200)' : 'var(--ui-color-neutral-800)'
      const monoForeground = isDark ? 'var(--ui-color-neutral-950)' : '#FFFFFF'
      rootStyle.setProperty('--ui-primary', monoPrimary)
      rootStyle.setProperty('--dk-primary', monoPrimary)
      rootStyle.setProperty('--dk-primary-hover', monoHover)
      rootStyle.setProperty('--dk-primary-foreground', monoForeground)
      rootStyle.setProperty('--dk-ring', monoPrimary)
      return
    }
    rootStyle.removeProperty('--ui-primary')
    rootStyle.removeProperty('--dk-primary')
    rootStyle.removeProperty('--dk-primary-hover')
    rootStyle.removeProperty('--dk-primary-foreground')
    rootStyle.removeProperty('--dk-ring')
  }

  function applyCustomizerSettings(
    primary: PrimaryColorName,
    neutral: NeutralColorName,
    radius: RadiusTokenValue
  ): void {
    primaryColor.value = primary
    neutralColor.value = neutral
    radiusToken.value = radius
    appConfig.ui.colors.primary = primary === 'black' ? 'neutral' : primary
    appConfig.ui.colors.neutral = neutral
    if (import.meta.client) {
      const rootStyle = document.documentElement.style
      rootStyle.setProperty('--ui-radius', radius)
      rootStyle.setProperty('--dk-radius', radius)
      syncMonochromePrimaryOverrides()
      persistPreferences()
    }
  }

  function loadStoredCustomizerPreferences(): void {
    if (!import.meta.client || hasLoadedStoredPreferences.value) return
    hasLoadedStoredPreferences.value = true
    try {
      const raw = localStorage.getItem(PREFERENCES_STORAGE_KEY)
      if (!raw) return
      const parsed = JSON.parse(raw) as {
        primary?: PrimaryColorName
        neutral?: NeutralColorName
        radius?: RadiusTokenValue
      }
      applyCustomizerSettings(
        parsed.primary ?? 'teal',
        parsed.neutral ?? 'slate',
        parsed.radius ?? DEFAULT_RADIUS_TOKEN
      )
    } catch {
      // Ignore malformed stored preferences
    }
  }

  function applyThemeMode(mode: ThemeMode): void {
    const resolvedMode = mode === ThemeMode.Dark ? ThemeMode.Dark : ThemeMode.Light
    activeThemeMode.value = resolvedMode
    loadStoredCustomizerPreferences()
    colorMode.preference = resolvedMode === ThemeMode.Dark ? 'dark' : 'light'
    applyCustomizerSettings(primaryColor.value, neutralColor.value, radiusToken.value)
  }

  return {
    activeThemeMode,
    primaryColor,
    neutralColor,
    radiusToken,
    applyCustomizerSettings,
    applyThemeMode
  }
}
