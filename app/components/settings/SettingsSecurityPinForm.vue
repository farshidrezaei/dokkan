<script setup lang="ts">
import { changePinSchema } from '~/schemas/validation'
import { validateWithZodSchema } from '~/utils/zodFormValidation'

export interface SecurityPinFormState {
  currentPin: string
  newPin: string
  confirmNewPin: string
}

const props = defineProps<{
  pinFormState: SecurityPinFormState
  isChanging: boolean
}>()

const emit = defineEmits<{
  submit: []
}>()

const { t } = useI18n()
</script>

<template>
  <UCard>
    <UForm
      :state="props.pinFormState"
      :validate="(state) => validateWithZodSchema(changePinSchema, state, t)"
      class="grid grid-cols-1 md:grid-cols-3 gap-4 items-start"
      @submit="emit('submit')"
    >
      <h2 class="text-lg font-bold md:col-span-3">{{ $t('settings.securityTitle') }}</h2>

      <UFormField name="currentPin" :label="$t('settings.currentPinLabel')" class="min-w-0" required>
        <CommonMaskedPinInput v-model="props.pinFormState.currentPin" />
      </UFormField>

      <UFormField name="newPin" :label="$t('settings.newPinLabel')" class="min-w-0" required>
        <CommonMaskedPinInput v-model="props.pinFormState.newPin" />
      </UFormField>

      <UFormField name="confirmNewPin" :label="$t('settings.confirmNewPinLabel')" class="min-w-0" required>
        <CommonMaskedPinInput v-model="props.pinFormState.confirmNewPin" />
      </UFormField>

      <div class="md:col-span-3 flex justify-end pt-3 border-t border-[var(--dk-border)]">
        <UButton type="submit" color="primary" size="xl" :loading="props.isChanging">
          {{ $t('settings.changePinButton') }}
        </UButton>
      </div>
    </UForm>
  </UCard>
</template>
