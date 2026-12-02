import { defineStore } from 'pinia'
import {
  CurrencyUnit,
  PrintPaperProfile,
  ThemeMode,
  type ShopConfiguration
} from '~/types/domain'

const DEFAULT_STALE_PRICE_THRESHOLD_DAYS = 30
const DEFAULT_BACKUP_RETENTION_WEEKS = 8
const DEFAULT_AUTO_LOCK_MINUTES = 15

export const useShopConfigurationStore = defineStore('shopConfiguration', () => {
  const isBootstrapping = ref(true)
  const isLocked = ref(false)
  const hasWeeklyBackup = ref(true)
  const configuration = ref<ShopConfiguration>({
    shopName: '',
    phoneNumber: '',
    address: '',
    currencyUnit: CurrencyUnit.Toman,
    hasRepairsModule: true,
    stalePriceThresholdDays: DEFAULT_STALE_PRICE_THRESHOLD_DAYS,
    printPaperProfile: PrintPaperProfile.Thermal80mm,
    backupDirectoryPath: '',
    backupRetentionWeeks: DEFAULT_BACKUP_RETENTION_WEEKS,
    themeMode: ThemeMode.Light,
    customThemeTokens: null,
    autoLockMinutes: DEFAULT_AUTO_LOCK_MINUTES,
    isInitialized: false
  })

  const currencyLabelKey = computed(() =>
    configuration.value.currencyUnit === CurrencyUnit.Toman
      ? 'common.currency.toman'
      : 'common.currency.rial'
  )

  function setLocked(locked: boolean): void {
    isLocked.value = locked
  }

  function updateConfiguration(nextConfiguration: ShopConfiguration): void {
    configuration.value = nextConfiguration
  }

  return {
    isBootstrapping,
    isLocked,
    hasWeeklyBackup,
    configuration,
    currencyLabelKey,
    setLocked,
    updateConfiguration
  }
})
