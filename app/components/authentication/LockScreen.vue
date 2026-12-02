<script setup lang="ts">
import { unlockApplicationSchema } from '~/schemas/validation'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useShopBootstrap } from '~/composables/useShopBootstrap'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianDigits } from '~/utils/persianNumbers'

const KEYPAD_DIGITS = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'] as const

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const { verifyOwnerPin } = useShopBootstrap()
const { formatApplicationError } = useApplicationNotifications()

const formState = reactive({
  pinCode: ''
})
const serverErrorMessage = ref<string | null>(null)
const isUnlocking = ref(false)
const pinInputRef = ref<{ focusInput?: () => void } | null>(null)

function focusPinInput(): void {
  pinInputRef.value?.focusInput?.()
}

onMounted(() => {
  focusPinInput()
  if (import.meta.client) {
    window.addEventListener('focus', focusPinInput)
  }
})

onBeforeUnmount(() => {
  if (import.meta.client) {
    window.removeEventListener('focus', focusPinInput)
  }
})

function appendDigit(digit: string): void {
  if (formState.pinCode.length < 8) {
    formState.pinCode += digit
    serverErrorMessage.value = null
  }
  focusPinInput()
}

function removeLastDigit(): void {
  formState.pinCode = formState.pinCode.slice(0, -1)
  serverErrorMessage.value = null
  focusPinInput()
}

function clearPin(): void {
  formState.pinCode = ''
  serverErrorMessage.value = null
  focusPinInput()
}

async function handleUnlock(): Promise<void> {
  serverErrorMessage.value = null
  const parsed = unlockApplicationSchema.safeParse(formState)
  if (!parsed.success) {
    return
  }

  isUnlocking.value = true
  try {
    await verifyOwnerPin(parsed.data.pinCode)
    formState.pinCode = ''
  } catch (error) {
    serverErrorMessage.value = formatApplicationError(error)
    formState.pinCode = ''
    focusPinInput()
  } finally {
    isUnlocking.value = false
  }
}
</script>

<template>
  <div class="flex-1 min-h-0 flex items-center justify-center p-6 bg-[var(--dk-background)]">
    <UCard class="w-full max-w-md">
      <div class="flex flex-col gap-6">
        <div class="flex flex-col items-center text-center gap-2">
          <div class="h-14 w-14 rounded-2xl bg-[var(--dk-primary)] text-[var(--dk-primary-foreground)] flex items-center justify-center">
            <UIcon name="i-lucide-lock" class="w-7 h-7" />
          </div>
          <h1 class="text-2xl font-bold text-[var(--dk-foreground)]">
            {{ configurationStore.configuration.shopName || $t('authentication.lockTitle') }}
          </h1>
          <p class="text-base text-[var(--dk-muted)]">
            {{ $t('authentication.lockSubtitle') }}
          </p>
        </div>

        <UAlert
          v-if="serverErrorMessage"
          color="error"
          variant="soft"
          icon="i-lucide-alert-circle"
          :title="serverErrorMessage"
        />

        <UForm
          :state="formState"
          :validate="(state) => validateWithZodSchema(unlockApplicationSchema, state, t)"
          class="flex flex-col gap-4"
          @submit="handleUnlock"
        >
          <UFormField name="pinCode" :label="$t('authentication.pinLabel')" required>
            <CommonMaskedPinInput
              ref="pinInputRef"
              v-model="formState.pinCode"
              :placeholder="$t('authentication.pinPlaceholder')"
              is-centered
              should-auto-focus
            />
          </UFormField>

          <div class="grid grid-cols-3 gap-2.5">
            <UButton
              v-for="digit in KEYPAD_DIGITS.slice(0, 9)"
              :key="digit"
              type="button"
              variant="outline"
              color="neutral"
              size="xl"
              class="justify-center text-xl font-bold h-14 dk-tabular-numbers"
              @click="appendDigit(digit)"
            >
              {{ formatPersianDigits(digit) }}
            </UButton>

            <UButton
              type="button"
              variant="soft"
              color="neutral"
              size="xl"
              class="justify-center h-14"
              @click="clearPin"
            >
              {{ $t('common.actions.clear') }}
            </UButton>

            <UButton
              type="button"
              variant="outline"
              color="neutral"
              size="xl"
              class="justify-center text-xl font-bold h-14 dk-tabular-numbers"
              @click="appendDigit('0')"
            >
              {{ formatPersianDigits('0') }}
            </UButton>

            <UButton
              type="button"
              variant="soft"
              color="neutral"
              size="xl"
              icon="i-lucide-delete"
              :aria-label="$t('authentication.backspacePin')"
              class="justify-center h-14"
              @click="removeLastDigit"
            />
          </div>

          <UButton
            type="submit"
            color="primary"
            size="xl"
            block
            icon="i-lucide-unlock"
            :loading="isUnlocking"
          >
            {{ $t('authentication.unlockButton') }}
          </UButton>
        </UForm>
      </div>
    </UCard>
  </div>
</template>
