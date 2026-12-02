import { ThemeMode, type ThemeColorTokens } from '~/types/domain'

const CUSTOM_TOKEN_CSS_MAP: Record<keyof ThemeColorTokens, string> = {
  background: '--dk-background',
  surface: '--dk-surface',
  surfaceElevated: '--dk-surface-elevated',
  border: '--dk-border',
  foreground: '--dk-foreground',
  muted: '--dk-muted',
  primary: '--dk-primary',
  primaryForeground: '--dk-primary-foreground',
  accent: '--dk-accent'
}

export function useApplicationTheme() {
  const colorMode = useColorMode()
  const activeThemeMode = useState<ThemeMode>('dokkan-theme-mode', () => ThemeMode.Light)

  function clearCustomCssTokens(): void {
    if (!import.meta.client) {
      return
    }
    const rootStyle = document.documentElement.style
    for (const cssVariable of Object.values(CUSTOM_TOKEN_CSS_MAP)) {
      rootStyle.removeProperty(cssVariable)
    }
  }

  function readComputedThemeTokens(): ThemeColorTokens {
    if (!import.meta.client) {
      return {
        background: '',
        surface: '',
        surfaceElevated: '',
        border: '',
        foreground: '',
        muted: '',
        primary: '',
        primaryForeground: '',
        accent: ''
      }
    }

    const computedStyle = getComputedStyle(document.documentElement)
    return {
      background: computedStyle.getPropertyValue('--dk-background').trim(),
      surface: computedStyle.getPropertyValue('--dk-surface').trim(),
      surfaceElevated: computedStyle.getPropertyValue('--dk-surface-elevated').trim(),
      border: computedStyle.getPropertyValue('--dk-border').trim(),
      foreground: computedStyle.getPropertyValue('--dk-foreground').trim(),
      muted: computedStyle.getPropertyValue('--dk-muted').trim(),
      primary: computedStyle.getPropertyValue('--dk-primary').trim(),
      primaryForeground: computedStyle.getPropertyValue('--dk-primary-foreground').trim(),
      accent: computedStyle.getPropertyValue('--dk-accent').trim()
    }
  }

  function applyThemeMode(mode: ThemeMode, customTokens?: ThemeColorTokens | null): void {
    activeThemeMode.value = mode

    if (mode === ThemeMode.Dark) {
      clearCustomCssTokens()
      colorMode.preference = 'dark'
      return
    }

    if (mode === ThemeMode.Light) {
      clearCustomCssTokens()
      colorMode.preference = 'light'
      return
    }

    colorMode.preference = 'light'
    if (import.meta.client && customTokens) {
      const rootStyle = document.documentElement.style
      for (const [tokenKey, cssVariable] of Object.entries(CUSTOM_TOKEN_CSS_MAP)) {
        const value = customTokens[tokenKey as keyof ThemeColorTokens]
        if (value) {
          rootStyle.setProperty(cssVariable, value)
        }
      }
    }
  }

  return {
    activeThemeMode,
    readComputedThemeTokens,
    applyThemeMode
  }
}
