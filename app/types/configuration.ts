import type { CurrencyUnit, PrintPaperProfile, ThemeMode } from './common'

export interface ThemeColorTokens {
  background: string
  surface: string
  surfaceElevated: string
  border: string
  foreground: string
  muted: string
  primary: string
  primaryForeground: string
  accent: string
}

export interface ShopConfiguration {
  shopName: string
  phoneNumber: string
  address: string
  currencyUnit: CurrencyUnit
  hasRepairsModule: boolean
  stalePriceThresholdDays: number
  printPaperProfile: PrintPaperProfile
  backupDirectoryPath: string
  backupRetentionWeeks: number
  themeMode: ThemeMode
  customThemeTokens?: ThemeColorTokens | null
  autoLockMinutes: number
  isInitialized: boolean
}

export interface BootstrapState {
  configuration: ShopConfiguration
  isLocked: boolean
  hasWeeklyBackup: boolean
}
