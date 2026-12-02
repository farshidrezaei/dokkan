<script setup lang="ts">
import { CurrencyUnit, PrintPaperProfile } from '~/types/domain'
import { initialSetupSchema } from '~/schemas/validation'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useShopBootstrap } from '~/composables/useShopBootstrap'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { pickBackupDirectoryPath } from '~/composables/useTauriCommands'

const { t } = useI18n()
const { completeInitialSetup } = useShopBootstrap()
const { notifySuccess, notifyError } = useApplicationNotifications()

const formState = reactive({
  shopName: '',
  phoneNumber: '',
  address: '',
  currencyUnit: CurrencyUnit.Toman,
  hasRepairsModule: true,
  printPaperProfile: PrintPaperProfile.Thermal80mm,
  backupDirectoryPath: '',
  ownerPin: '',
  confirmPin: ''
})
const isSubmitting = ref(false)

const currencyOptions = computed(() => [
  { label: t('common.currency.toman'), value: CurrencyUnit.Toman },
  { label: t('common.currency.rial'), value: CurrencyUnit.Rial }
])

const printProfileOptions = computed(() => [
  { label: t('settings.printProfiles.thermal80mm'), value: PrintPaperProfile.Thermal80mm },
  { label: t('settings.printProfiles.a5'), value: PrintPaperProfile.A5 },
  { label: t('settings.printProfiles.a4'), value: PrintPaperProfile.A4 }
])

async function handleBrowseBackupFolder(): Promise<void> {
  const chosen = await pickBackupDirectoryPath()
  if (chosen) {
    formState.backupDirectoryPath = chosen
  }
}

async function handleSubmitSetup(): Promise<void> {
  const parsed = initialSetupSchema.safeParse(formState)
  if (!parsed.success) {
    return
  }

  isSubmitting.value = true
  try {
    await completeInitialSetup({
      shopName: parsed.data.shopName,
      phoneNumber: parsed.data.phoneNumber,
      address: parsed.data.address,
      currencyUnit: parsed.data.currencyUnit,
      hasRepairsModule: parsed.data.hasRepairsModule,
      printPaperProfile: parsed.data.printPaperProfile,
      backupDirectoryPath: parsed.data.backupDirectoryPath,
      ownerPin: parsed.data.ownerPin
    })
    notifySuccess('authentication.setupSuccess')
  } catch (error) {
    notifyError(error)
  } finally {
    isSubmitting.value = false
  }
}
</script>

<template>
  <div class="flex-1 min-h-0 overflow-y-auto flex items-center justify-center p-6 bg-[var(--dk-background)]">
    <UCard class="w-full max-w-2xl">
      <div class="flex flex-col gap-6">
        <div class="flex items-center gap-4">
          <div class="h-14 w-14 rounded-2xl bg-[var(--dk-primary)] text-[var(--dk-primary-foreground)] flex items-center justify-center shrink-0">
            <UIcon name="i-lucide-store" class="w-7 h-7" />
          </div>
          <div class="flex flex-col gap-1">
            <h1 class="text-2xl font-bold text-[var(--dk-foreground)]">
              {{ $t('authentication.setupTitle') }}
            </h1>
            <p class="text-base text-[var(--dk-muted)]">
              {{ $t('authentication.setupSubtitle') }}
            </p>
          </div>
        </div>

        <UForm
          :state="formState"
          :validate="(state) => validateWithZodSchema(initialSetupSchema, state, t)"
          class="grid grid-cols-1 md:grid-cols-2 gap-4"
          @submit="handleSubmitSetup"
        >
          <UFormField name="shopName" :label="$t('authentication.shopNameLabel')" class="md:col-span-2" required>
            <UInput
              v-model="formState.shopName"
              size="xl"
              :placeholder="$t('authentication.shopNamePlaceholder')"
              class="w-full"
            />
          </UFormField>

          <UFormField name="phoneNumber" :label="$t('authentication.phoneLabel')" required>
            <CommonMaskedPhoneInput
              v-model="formState.phoneNumber"
              :placeholder="$t('authentication.phonePlaceholder')"
            />
          </UFormField>

          <UFormField name="currencyUnit" :label="$t('authentication.currencyLabel')">
            <USelect
              v-model="formState.currencyUnit"
              :items="currencyOptions"
              size="xl"
              class="w-full"
            />
          </UFormField>

          <UFormField name="address" :label="$t('authentication.addressLabel')" class="md:col-span-2">
            <UInput
              v-model="formState.address"
              size="xl"
              :placeholder="$t('authentication.addressPlaceholder')"
              class="w-full"
            />
          </UFormField>

          <UFormField name="printPaperProfile" :label="$t('settings.printProfileLabel')">
            <USelect
              v-model="formState.printPaperProfile"
              :items="printProfileOptions"
              size="xl"
              class="w-full"
            />
          </UFormField>

          <UFormField name="hasRepairsModule" class="flex items-end pb-1">
            <div class="p-3 rounded-xl border border-[var(--dk-border)] bg-[var(--dk-surface-elevated)] w-full flex items-center justify-between gap-3">
              <span class="text-base font-medium">{{ $t('authentication.enableRepairsLabel') }}</span>
              <USwitch v-model="formState.hasRepairsModule" size="lg" />
            </div>
          </UFormField>

          <UFormField name="backupDirectoryPath" :label="$t('authentication.backupPathLabel')" class="md:col-span-2">
            <div class="flex gap-2">
              <UInput
                v-model="formState.backupDirectoryPath"
                size="xl"
                :placeholder="$t('authentication.backupPathPlaceholder')"
                class="flex-1"
              />
              <UButton
                type="button"
                size="xl"
                variant="outline"
                color="neutral"
                icon="i-lucide-folder"
                @click="handleBrowseBackupFolder"
              >
                {{ $t('common.actions.browse') }}
              </UButton>
            </div>
          </UFormField>

          <UFormField name="ownerPin" :label="$t('authentication.ownerPinLabel')" required>
            <CommonMaskedPinInput
              v-model="formState.ownerPin"
              :placeholder="$t('authentication.pinPlaceholder')"
            />
          </UFormField>

          <UFormField name="confirmPin" :label="$t('authentication.confirmPinLabel')" required>
            <CommonMaskedPinInput
              v-model="formState.confirmPin"
              :placeholder="$t('authentication.pinPlaceholder')"
            />
          </UFormField>

          <div class="md:col-span-2 pt-2">
            <UButton
              type="submit"
              color="primary"
              size="xl"
              block
              icon="i-lucide-check-circle-2"
              :loading="isSubmitting"
            >
              {{ $t('authentication.completeSetupButton') }}
            </UButton>
          </div>
        </UForm>
      </div>
    </UCard>
  </div>
</template>
