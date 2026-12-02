import type { BootstrapState, ShopConfiguration } from '~/types/domain'
import { invokeBackendCommand, isTauriRuntime } from '~/composables/useTauriCommands'
import { useApplicationTheme } from '~/composables/useApplicationTheme'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'

export function useShopBootstrap() {
  const configurationStore = useShopConfigurationStore()
  const { applyThemeMode } = useApplicationTheme()

  async function loadBootstrapState(): Promise<void> {
    configurationStore.isBootstrapping = true
    try {
      if (!isTauriRuntime()) {
        configurationStore.configuration.isInitialized = true
        configurationStore.setLocked(false)
        return
      }

      const state = await invokeBackendCommand<BootstrapState>('get_bootstrap_state')
      configurationStore.updateConfiguration(state.configuration)
      configurationStore.hasWeeklyBackup = state.hasWeeklyBackup
      configurationStore.setLocked(state.isLocked)
      applyThemeMode(state.configuration.themeMode, state.configuration.customThemeTokens)
    } finally {
      configurationStore.isBootstrapping = false
    }
  }

  async function completeInitialSetup(payload: {
    shopName: string
    phoneNumber: string
    address: string
    currencyUnit: ShopConfiguration['currencyUnit']
    hasRepairsModule: boolean
    printPaperProfile: ShopConfiguration['printPaperProfile']
    backupDirectoryPath: string
    ownerPin: string
  }): Promise<ShopConfiguration> {
    const savedConfiguration = await invokeBackendCommand<ShopConfiguration>(
      'complete_initial_setup',
      { input: payload }
    )
    configurationStore.updateConfiguration(savedConfiguration)
    configurationStore.setLocked(false)
    return savedConfiguration
  }

  async function verifyOwnerPin(pinCode: string): Promise<boolean> {
    const isValid = await invokeBackendCommand<boolean>('verify_owner_pin', {
      pinCode
    })
    if (isValid) {
      configurationStore.setLocked(false)
    }
    return isValid
  }

  async function updateShopConfiguration(payload: {
    shopName: string
    phoneNumber: string
    address: string
    currencyUnit: ShopConfiguration['currencyUnit']
    hasRepairsModule: boolean
    stalePriceThresholdDays: number
    printPaperProfile: ShopConfiguration['printPaperProfile']
    backupDirectoryPath: string
    backupRetentionWeeks: number
    themeMode: ShopConfiguration['themeMode']
    customThemeTokens?: ShopConfiguration['customThemeTokens']
    autoLockMinutes: number
  }): Promise<ShopConfiguration> {
    const updated = await invokeBackendCommand<ShopConfiguration>('update_shop_configuration', {
      input: payload
    })
    configurationStore.updateConfiguration(updated)
    applyThemeMode(updated.themeMode, updated.customThemeTokens)
    return updated
  }

  async function refreshWeeklyBackupHealth(): Promise<void> {
    if (!isTauriRuntime() || !configurationStore.configuration.isInitialized) {
      return
    }
    const state = await invokeBackendCommand<BootstrapState>('get_bootstrap_state')
    configurationStore.hasWeeklyBackup = state.hasWeeklyBackup
  }

  async function changeOwnerPin(currentPin: string, newPin: string): Promise<void> {
    await invokeBackendCommand<void>('change_owner_pin', {
      input: { currentPin, newPin }
    })
  }

  return {
    loadBootstrapState,
    completeInitialSetup,
    verifyOwnerPin,
    updateShopConfiguration,
    refreshWeeklyBackupHealth,
    changeOwnerPin
  }
}
