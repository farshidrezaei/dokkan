export type PrimaryColorName =
  | 'black'
  | 'red'
  | 'orange'
  | 'amber'
  | 'yellow'
  | 'lime'
  | 'green'
  | 'emerald'
  | 'teal'
  | 'cyan'
  | 'sky'
  | 'blue'
  | 'indigo'
  | 'violet'
  | 'purple'
  | 'pink'
  | 'rose'

export type NeutralColorName = 'slate' | 'gray' | 'zinc' | 'neutral' | 'stone'

export type RadiusTokenValue =
  | '0rem'
  | '0.125rem'
  | '0.25rem'
  | '0.375rem'
  | '0.5rem'
  | '0.625rem'
  | '0.75rem'

export interface ColorPaletteOption<T extends string> {
  value: T
  labelKey: string
  swatchHex: string
}

export interface ThemeCustomizerPreset {
  id: string
  labelKey: string
  primary: PrimaryColorName
  neutral: NeutralColorName
  radius: RadiusTokenValue
}

export const DEFAULT_RADIUS_TOKEN: RadiusTokenValue = '0.5rem'

export const PRIMARY_COLOR_OPTIONS: ColorPaletteOption<PrimaryColorName>[] = [
  { value: 'teal', labelKey: 'settings.themeCustomizer.colors.teal', swatchHex: '#0F766E' },
  { value: 'emerald', labelKey: 'settings.themeCustomizer.colors.emerald', swatchHex: '#059669' },
  { value: 'green', labelKey: 'settings.themeCustomizer.colors.green', swatchHex: '#16A34A' },
  { value: 'lime', labelKey: 'settings.themeCustomizer.colors.lime', swatchHex: '#65A30D' },
  { value: 'cyan', labelKey: 'settings.themeCustomizer.colors.cyan', swatchHex: '#0891B2' },
  { value: 'sky', labelKey: 'settings.themeCustomizer.colors.sky', swatchHex: '#0284C7' },
  { value: 'blue', labelKey: 'settings.themeCustomizer.colors.blue', swatchHex: '#2563EB' },
  { value: 'indigo', labelKey: 'settings.themeCustomizer.colors.indigo', swatchHex: '#4F46E5' },
  { value: 'violet', labelKey: 'settings.themeCustomizer.colors.violet', swatchHex: '#7C3AED' },
  { value: 'purple', labelKey: 'settings.themeCustomizer.colors.purple', swatchHex: '#9333EA' },
  { value: 'pink', labelKey: 'settings.themeCustomizer.colors.pink', swatchHex: '#DB2777' },
  { value: 'rose', labelKey: 'settings.themeCustomizer.colors.rose', swatchHex: '#E11D48' },
  { value: 'red', labelKey: 'settings.themeCustomizer.colors.red', swatchHex: '#DC2626' },
  { value: 'orange', labelKey: 'settings.themeCustomizer.colors.orange', swatchHex: '#EA580C' },
  { value: 'amber', labelKey: 'settings.themeCustomizer.colors.amber', swatchHex: '#D97706' },
  { value: 'yellow', labelKey: 'settings.themeCustomizer.colors.yellow', swatchHex: '#CA8A04' },
  { value: 'black', labelKey: 'settings.themeCustomizer.colors.black', swatchHex: '#171717' }
]

export const NEUTRAL_COLOR_OPTIONS: ColorPaletteOption<NeutralColorName>[] = [
  { value: 'slate', labelKey: 'settings.themeCustomizer.colors.slate', swatchHex: '#64748B' },
  { value: 'gray', labelKey: 'settings.themeCustomizer.colors.gray', swatchHex: '#6B7280' },
  { value: 'zinc', labelKey: 'settings.themeCustomizer.colors.zinc', swatchHex: '#71717A' },
  { value: 'neutral', labelKey: 'settings.themeCustomizer.colors.neutral', swatchHex: '#737373' },
  { value: 'stone', labelKey: 'settings.themeCustomizer.colors.stone', swatchHex: '#78716C' }
]

export const RADIUS_OPTIONS: RadiusTokenValue[] = [
  '0rem',
  '0.125rem',
  '0.25rem',
  '0.375rem',
  '0.5rem',
  '0.625rem',
  '0.75rem'
]

export const CUSTOMIZER_PRESETS: ThemeCustomizerPreset[] = [
  { id: 'default', labelKey: 'settings.themeCustomizer.presets.default', primary: 'teal', neutral: 'slate', radius: '0.5rem' },
  { id: 'mono', labelKey: 'settings.themeCustomizer.presets.mono', primary: 'black', neutral: 'neutral', radius: '0.25rem' },
  { id: 'cobalt', labelKey: 'settings.themeCustomizer.presets.cobalt', primary: 'blue', neutral: 'slate', radius: '0.5rem' },
  { id: 'sky', labelKey: 'settings.themeCustomizer.presets.sky', primary: 'sky', neutral: 'slate', radius: '0.5rem' },
  { id: 'mint', labelKey: 'settings.themeCustomizer.presets.mint', primary: 'emerald', neutral: 'zinc', radius: '0.5rem' },
  { id: 'iris', labelKey: 'settings.themeCustomizer.presets.iris', primary: 'indigo', neutral: 'slate', radius: '0.5rem' },
  { id: 'crimson', labelKey: 'settings.themeCustomizer.presets.crimson', primary: 'red', neutral: 'neutral', radius: '0.375rem' },
  { id: 'coral', labelKey: 'settings.themeCustomizer.presets.coral', primary: 'rose', neutral: 'stone', radius: '0.625rem' },
  { id: 'sunset', labelKey: 'settings.themeCustomizer.presets.sunset', primary: 'orange', neutral: 'stone', radius: '0.5rem' }
]
