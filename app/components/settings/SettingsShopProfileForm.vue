<script setup lang="ts">
import { CurrencyUnit, PrintPaperProfile } from '~/types/domain'
import {
  MAXIMUM_AUTO_LOCK_MINUTES,
  MAXIMUM_RETENTION_WEEKS,
  MAXIMUM_STALE_DAYS,
  MINIMUM_AUTO_LOCK_MINUTES,
  MINIMUM_RETENTION_WEEKS,
  MINIMUM_STALE_DAYS,
  updateShopConfigurationSchema
} from '~/schemas/validation'
import { validateWithZodSchema } from '~/utils/zodFormValidation'

export interface ShopProfileFormState {
  shopName: string
  phoneNumber: string
  address: string
  currencyUnit: CurrencyUnit
  hasRepairsModule: boolean
  printPaperProfile: PrintPaperProfile
  stalePriceThresholdDays: number
  backupDirectoryPath: string
  backupRetentionWeeks: number
  autoLockMinutes: number
}

const props = defineProps<{
  profileFormState: ShopProfileFormState
  buildPayload: () => unknown
  isSaving: boolean
}>()

const emit = defineEmits<{
  'browse-backup-folder': []
  submit: []
}>()

const { t } = useI18n()

const currencyOptions = computed(() => [
  { label: t('common.currency.toman'), value: CurrencyUnit.Toman },
  { label: t('common.currency.rial'), value: CurrencyUnit.Rial }
])

const printProfileOptions = computed(() => [
  { label: t('settings.printProfiles.thermal80mm'), value: PrintPaperProfile.Thermal80mm },
  { label: t('settings.printProfiles.a5'), value: PrintPaperProfile.A5 },
  { label: t('settings.printProfiles.a4'), value: PrintPaperProfile.A4 }
])
</script>

<template>
  <UCard>
    <UForm
      :state="props.profileFormState"
      :validate="() => validateWithZodSchema(updateShopConfigurationSchema, props.buildPayload(), t)"
      class="grid grid-cols-1 md:grid-cols-2 gap-4"
      @submit="emit('submit')"
    >
      <h2 class="text-lg font-bold md:col-span-2">{{ $t('settings.shopProfileTitle') }}</h2>

      <UFormField name="shopName" :label="$t('authentication.shopNameLabel')" class="md:col-span-2 min-w-0" required>
        <UInput v-model="props.profileFormState.shopName" size="xl" class="w-full" />
      </UFormField>

      <UFormField name="phoneNumber" :label="$t('authentication.phoneLabel')" class="min-w-0" required>
        <CommonMaskedPhoneInput v-model="props.profileFormState.phoneNumber" />
      </UFormField>

      <UFormField name="currencyUnit" :label="$t('authentication.currencyLabel')" class="min-w-0">
        <USelect
          v-model="props.profileFormState.currencyUnit"
          :items="currencyOptions"
          size="xl"
          class="w-full"
        />
      </UFormField>

      <UFormField name="address" :label="$t('authentication.addressLabel')" class="md:col-span-2 min-w-0">
        <UInput v-model="props.profileFormState.address" size="xl" class="w-full" />
      </UFormField>

      <UFormField name="printPaperProfile" :label="$t('settings.printProfileLabel')" class="min-w-0">
        <USelect
          v-model="props.profileFormState.printPaperProfile"
          :items="printProfileOptions"
          size="xl"
          class="w-full"
        />
      </UFormField>

      <UFormField name="stalePriceThresholdDays" :label="$t('settings.staleDaysLabel')" class="min-w-0">
        <UInputNumber
          v-model="props.profileFormState.stalePriceThresholdDays"
          :min="MINIMUM_STALE_DAYS"
          :max="MAXIMUM_STALE_DAYS"
          :step="1"
          size="xl"
          class="w-full dk-tabular-numbers"
        />
      </UFormField>

      <UFormField name="backupDirectoryPath" :label="$t('authentication.backupPathLabel')" class="md:col-span-2 min-w-0">
        <div class="flex flex-col sm:flex-row gap-2">
          <UInput v-model="props.profileFormState.backupDirectoryPath" size="xl" class="flex-1 min-w-0" />
          <UButton
            type="button"
            variant="outline"
            color="neutral"
            size="xl"
            icon="i-lucide-folder"
            class="shrink-0"
            @click="emit('browse-backup-folder')"
          >
            {{ $t('common.actions.browse') }}
          </UButton>
        </div>
      </UFormField>

      <UFormField name="backupRetentionWeeks" :label="$t('settings.retentionWeeksLabel')" class="min-w-0">
        <UInputNumber
          v-model="props.profileFormState.backupRetentionWeeks"
          :min="MINIMUM_RETENTION_WEEKS"
          :max="MAXIMUM_RETENTION_WEEKS"
          :step="1"
          size="xl"
          class="w-full dk-tabular-numbers"
        />
      </UFormField>

      <UFormField name="autoLockMinutes" :label="$t('settings.autoLockMinutesLabel')" class="min-w-0">
        <UInputNumber
          v-model="props.profileFormState.autoLockMinutes"
          :min="MINIMUM_AUTO_LOCK_MINUTES"
          :max="MAXIMUM_AUTO_LOCK_MINUTES"
          :step="1"
          size="xl"
          class="w-full dk-tabular-numbers"
        />
      </UFormField>

      <UFormField name="hasRepairsModule" class="md:col-span-2 flex items-end pb-1 min-w-0">
        <div class="p-3 rounded-xl border border-[var(--dk-border)] bg-[var(--dk-surface-elevated)] w-full flex items-center justify-between gap-3">
          <span class="text-base font-medium">{{ $t('authentication.enableRepairsLabel') }}</span>
          <USwitch v-model="props.profileFormState.hasRepairsModule" size="lg" class="shrink-0" />
        </div>
      </UFormField>

      <div class="md:col-span-2 flex justify-end pt-3 border-t border-[var(--dk-border)]">
        <UButton type="submit" color="primary" size="xl" :loading="props.isSaving">
          {{ $t('common.actions.save') }}
        </UButton>
      </div>
    </UForm>
  </UCard>
</template>
