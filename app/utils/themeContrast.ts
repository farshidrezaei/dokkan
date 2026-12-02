import type { ThemeColorTokens } from '~/types/domain'

const HEX_COLOR_PATTERN = /^#([0-9a-fA-F]{6})$/
export const WCAG_MINIMUM_BODY_CONTRAST = 4.5

export interface ThemePresetDefinition {
  id: string
  labelKey: string
  tokens: ThemeColorTokens
}

export const THEME_PRESETS: ThemePresetDefinition[] = [
  {
    id: 'dokkan-teal',
    labelKey: 'settings.themePresets.dokkanTeal',
    tokens: {
      background: '#F8FAFC',
      surface: '#FFFFFF',
      surfaceElevated: '#F1F5F9',
      border: '#CBD5E1',
      foreground: '#0F172A',
      muted: '#475569',
      primary: '#0F766E',
      primaryForeground: '#FFFFFF',
      accent: '#1D4ED8'
    }
  },
  {
    id: 'royal-indigo',
    labelKey: 'settings.themePresets.royalIndigo',
    tokens: {
      background: '#F8FAFC',
      surface: '#FFFFFF',
      surfaceElevated: '#EEF2FF',
      border: '#C7D2FE',
      foreground: '#1E1B4B',
      muted: '#475569',
      primary: '#4338CA',
      primaryForeground: '#FFFFFF',
      accent: '#0284C7'
    }
  },
  {
    id: 'warm-amber',
    labelKey: 'settings.themePresets.warmAmber',
    tokens: {
      background: '#FFFBEB',
      surface: '#FFFFFF',
      surfaceElevated: '#FEF3C7',
      border: '#FDE68A',
      foreground: '#1C1917',
      muted: '#57534E',
      primary: '#B45309',
      primaryForeground: '#FFFFFF',
      accent: '#0F766E'
    }
  },
  {
    id: 'ocean-slate',
    labelKey: 'settings.themePresets.oceanSlate',
    tokens: {
      background: '#0B1120',
      surface: '#111827',
      surfaceElevated: '#1E293B',
      border: '#334155',
      foreground: '#F8FAFC',
      muted: '#94A3B8',
      primary: '#14B8A6',
      primaryForeground: '#042F2E',
      accent: '#60A5FA'
    }
  }
]

function parseHexToRgb(hex: string): [number, number, number] | null {
  const match = HEX_COLOR_PATTERN.exec(hex.trim())
  if (!match || !match[1]) return null
  const value = Number.parseInt(match[1], 16)
  return [(value >> 16) & 255, (value >> 8) & 255, value & 255]
}

function linearizeChannel(channel255: number): number {
  const srgb = channel255 / 255
  return srgb <= 0.03928 ? srgb / 12.92 : ((srgb + 0.055) / 1.055) ** 2.4
}

export function computeRelativeLuminance(hex: string): number {
  const rgb = parseHexToRgb(hex)
  if (!rgb) return 1
  const [r, g, b] = rgb
  return (
    0.2126 * linearizeChannel(r) +
    0.7152 * linearizeChannel(g) +
    0.0722 * linearizeChannel(b)
  )
}

export function computeWcagContrastRatio(hexA: string, hexB: string): number {
  const lumA = computeRelativeLuminance(hexA)
  const lumB = computeRelativeLuminance(hexB)
  const lighter = Math.max(lumA, lumB)
  const darker = Math.min(lumA, lumB)
  return Number(((lighter + 0.05) / (darker + 0.05)).toFixed(2))
}

export function isDarkHexColor(hex: string): boolean {
  return computeRelativeLuminance(hex) < 0.25
}

export function resolveAccessibleForeground(backgroundHex: string): string {
  const contrastWithWhite = computeWcagContrastRatio(backgroundHex, '#FFFFFF')
  const contrastWithDark = computeWcagContrastRatio(backgroundHex, '#0F172A')
  return contrastWithWhite >= contrastWithDark ? '#FFFFFF' : '#0F172A'
}
