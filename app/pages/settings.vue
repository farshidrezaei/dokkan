<script setup lang="ts">
import type { TabsItem } from '@nuxt/ui'
import { ThemeMode, type ThemeColorTokens } from '~/types/domain'
import { changePinSchema, updateShopConfigurationSchema } from '~/schemas/validation'
import { useApplicationTheme } from '~/composables/useApplicationTheme'
import { useShopBootstrap } from '~/composables/useShopBootstrap'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { pickBackupDirectoryPath } from '~/composables/useTauriCommands'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import type { ShopProfileFormState } from '~/components/settings/SettingsShopProfileForm.vue'
import type { SecurityPinFormState } from '~/components/settings/SettingsSecurityPinForm.vue'

const enum SettingsTab {
  Appearance = 'appearance',
  Profile = 'profile',
  Security = 'security'
}

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const { activeThemeMode, readComputedThemeTokens, applyThemeMode } = useApplicationTheme()
const { updateShopConfiguration, changeOwnerPin } = useShopBootstrap()
const { notifySuccess, notifyError } = useApplicationNotifications()

const activeTab = ref<string>(SettingsTab.Appearance)

const settingsTabs = computed<TabsItem[]>(() => [
  {
    label: t('settings.tabs.appearance'),
    value: SettingsTab.Appearance,
    icon: 'i-lucide-palette'
  },
  {
    label: t('settings.tabs.profile'),
    value: SettingsTab.Profile,
    icon: 'i-lucide-store'
  },
  {
    label: t('settings.tabs.security'),
    value: SettingsTab.Security,
    icon: 'i-lucide-shield-check'
  }
])

const profileFormState = reactive<ShopProfileFormState>({
  shopName: configurationStore.configuration.shopName,
  phoneNumber: configurationStore.configuration.phoneNumber,
  address: configurationStore.configuration.address,
  currencyUnit: configurationStore.configuration.currencyUnit,
  hasRepairsModule: configurationStore.configuration.hasRepairsModule,
  printPaperProfile: configurationStore.configuration.printPaperProfile,
  stalePriceThresholdDays: configurationStore.configuration.stalePriceThresholdDays,
  backupDirectoryPath: configurationStore.configuration.backupDirectoryPath,
  backupRetentionWeeks: configurationStore.configuration.backupRetentionWeeks,
  autoLockMinutes: configurationStore.configuration.autoLockMinutes
})
const customTokens = ref<ThemeColorTokens>(readComputedThemeTokens())

const pinFormState = reactive<SecurityPinFormState>({
  currentPin: '',
  newPin: '',
  confirmNewPin: ''
})
const isSavingProfile = ref(false)
const isChangingPin = ref(false)

onMounted(() => {
  const current = configurationStore.configuration
  profileFormState.shopName = current.shopName
  profileFormState.phoneNumber = current.phoneNumber
  profileFormState.address = current.address
  profileFormState.currencyUnit = current.currencyUnit
  profileFormState.hasRepairsModule = current.hasRepairsModule
  profileFormState.printPaperProfile = current.printPaperProfile
  profileFormState.stalePriceThresholdDays = current.stalePriceThresholdDays
  profileFormState.backupDirectoryPath = current.backupDirectoryPath
  profileFormState.backupRetentionWeeks = current.backupRetentionWeeks
  profileFormState.autoLockMinutes = current.autoLockMinutes
  customTokens.value = current.customThemeTokens ?? readComputedThemeTokens()
})

function buildConfigurationPayload() {
  return {
    shopName: profileFormState.shopName,
    phoneNumber: profileFormState.phoneNumber,
    address: profileFormState.address,
    currencyUnit: profileFormState.currencyUnit,
    hasRepairsModule: profileFormState.hasRepairsModule,
    stalePriceThresholdDays: Number(profileFormState.stalePriceThresholdDays),
    printPaperProfile: profileFormState.printPaperProfile,
    backupDirectoryPath: profileFormState.backupDirectoryPath,
    backupRetentionWeeks: Number(profileFormState.backupRetentionWeeks),
    autoLockMinutes: Number(profileFormState.autoLockMinutes),
    themeMode: activeThemeMode.value,
    customThemeTokens: activeThemeMode.value === ThemeMode.Custom ? customTokens.value : null
  }
}

function selectThemeMode(mode: ThemeMode): void {
  if (mode === ThemeMode.Custom) {
    customTokens.value = configurationStore.configuration.customThemeTokens ?? readComputedThemeTokens()
    applyThemeMode(ThemeMode.Custom, customTokens.value)
    return
  }
  applyThemeMode(mode)
}

function handleCustomColorUpdate(): void {
  applyThemeMode(ThemeMode.Custom, customTokens.value)
}

async function handleBrowseBackupFolder(): Promise<void> {
  const chosen = await pickBackupDirectoryPath()
  if (chosen) {
    profileFormState.backupDirectoryPath = chosen
  }
}

async function handleSaveConfiguration(): Promise<void> {
  const candidate = buildConfigurationPayload()
  const parsed = updateShopConfigurationSchema.safeParse(candidate)
  if (!parsed.success) {
    return
  }

  isSavingProfile.value = true
  try {
    await updateShopConfiguration({
      ...parsed.data,
      customThemeTokens: parsed.data.customThemeTokens ?? null
    })
    notifySuccess('common.notifications.saved')
  } catch (error) {
    notifyError(error)
  } finally {
    isSavingProfile.value = false
  }
}

async function handleChangePin(): Promise<void> {
  const parsed = changePinSchema.safeParse(pinFormState)
  if (!parsed.success) {
    return
  }

  isChangingPin.value = true
  try {
    await changeOwnerPin(parsed.data.currentPin, parsed.data.newPin)
    pinFormState.currentPin = ''
    pinFormState.newPin = ''
    pinFormState.confirmNewPin = ''
    notifySuccess('settings.pinChangedSuccess')
  } catch (error) {
    notifyError(error)
  } finally {
    isChangingPin.value = false
  }
}
</script>

<template>
  <div class="flex flex-col gap-6 max-w-4xl mx-auto">
    <CommonModulePageHeader title-key="settings.title" />

    <UTabs
      v-model="activeTab"
      :items="settingsTabs"
      :content="false"
      variant="pill"
      size="lg"
    />

    <SettingsThemeSection
      v-if="activeTab === SettingsTab.Appearance"
      :active-theme-mode="activeThemeMode"
      :custom-tokens="customTokens"
      :is-saving="isSavingProfile"
      @select-mode="selectThemeMode"
      @update-custom-color="handleCustomColorUpdate"
      @save="handleSaveConfiguration"
    />

    <SettingsShopProfileForm
      v-else-if="activeTab === SettingsTab.Profile"
      :profile-form-state="profileFormState"
      :build-payload="buildConfigurationPayload"
      :is-saving="isSavingProfile"
      @browse-backup-folder="handleBrowseBackupFolder"
      @submit="handleSaveConfiguration"
    />

    <SettingsSecurityPinForm
      v-else
      :pin-form-state="pinFormState"
      :is-changing="isChangingPin"
      @submit="handleChangePin"
    />
  </div>
</template>
