<script setup lang="ts">
import { ConfirmationTier, type CustomerHistory } from '~/types/domain'
import { customerLedgerAdjustmentSchema } from '~/schemas/customer'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useCustomers } from '~/composables/useCustomers'
import { usePrintableDocument } from '~/composables/usePrintableDocument'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  open: boolean
  customerId: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  updated: []
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const { getCustomerHistory, adjustCustomerLedger, permanentlyDeleteCustomer } = useCustomers()
const { printCustomerStatement } = usePrintableDocument()
const { notifySuccess, notifyError } = useApplicationNotifications()

const history = ref<CustomerHistory | null>(null)
const isLoading = ref(false)
const isDeleteConfirmOpen = ref(false)
const isDeletingCustomer = ref(false)
const formState = reactive<{
  entryKind: 'payment' | 'charge'
  amount: number
  notes: string
}>({
  entryKind: 'payment',
  amount: 0,
  notes: ''
})
const isSubmitting = ref(false)

const entryKindOptions = computed(() => [
  { label: t('customers.ledger.recordPayment'), value: 'payment' },
  { label: t('customers.ledger.recordCharge'), value: 'charge' }
])

function buildAdjustmentPayload() {
  return {
    customerId: props.customerId ?? '',
    entryKind: formState.entryKind,
    amount: formState.amount,
    notes: formState.notes.trim() || null
  }
}

async function loadHistory(): Promise<void> {
  if (!props.customerId) return
  isLoading.value = true
  try {
    history.value = await getCustomerHistory(props.customerId)
  } catch (error) {
    notifyError(error)
  } finally {
    isLoading.value = false
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      formState.amount = 0
      formState.notes = ''
      void loadHistory()
    }
  }
)

async function handleAddAdjustment(): Promise<void> {
  if (!props.customerId) return
  const candidate = buildAdjustmentPayload()
  if (!customerLedgerAdjustmentSchema.safeParse(candidate).success) return

  isSubmitting.value = true
  try {
    await adjustCustomerLedger(candidate)
    formState.amount = 0
    formState.notes = ''
    notifySuccess('common.notifications.saved')
    await loadHistory()
    emit('updated')
  } catch (error) {
    notifyError(error)
  } finally {
    isSubmitting.value = false
  }
}

async function handleConfirmedPermanentDelete(): Promise<void> {
  if (!props.customerId) return
  isDeletingCustomer.value = true
  try {
    await permanentlyDeleteCustomer(props.customerId)
    isDeleteConfirmOpen.value = false
    notifySuccess('common.notifications.saved')
    emit('updated')
    emit('update:open', false)
  } catch (error) {
    notifyError(error)
  } finally {
    isDeletingCustomer.value = false
  }
}
</script>

<template>
  <UModal :open="props.open" class="max-w-3xl" @update:open="emit('update:open', $event)">
    <template #content>
      <div
        class="w-full min-w-0 p-6 flex flex-col gap-5 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto overflow-x-hidden"
      >
        <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3 min-w-0">
          <h3 class="text-xl font-bold min-w-0">{{ $t('customers.ledger.historyTitle') }}</h3>
          <div class="flex items-center gap-2 shrink-0">
            <UButton
              v-if="history"
              variant="outline"
              color="neutral"
              size="md"
              icon="i-lucide-printer"
              @click="printCustomerStatement(history)"
            >
              {{ $t('customers.printStatementButton') }}
            </UButton>
            <UButton
              variant="ghost"
              color="neutral"
              icon="i-lucide-x"
              :aria-label="$t('common.actions.close')"
              @click="emit('update:open', false)"
            />
          </div>
        </div>

        <div v-if="isLoading" class="flex flex-col gap-3">
          <USkeleton class="h-16 w-full" />
          <USkeleton class="h-32 w-full" />
        </div>

        <template v-else-if="history">
          <UCard>
            <div class="flex flex-wrap items-center justify-between gap-4">
              <div>
                <div class="text-lg font-bold">{{ history.customer.fullName }}</div>
                <div class="text-sm text-[var(--dk-muted)] dk-tabular-numbers">
                  {{ formatPersianDigits(history.customer.phoneNumber) }}
                </div>
              </div>
              <div class="text-end">
                <div class="text-xs text-[var(--dk-muted)]">{{ $t('customers.ledger.balanceLabel') }}</div>
                <div
                  class="text-xl font-bold dk-tabular-numbers"
                  :class="
                    history.customer.balance > 0
                      ? 'text-[var(--dk-danger)]'
                      : history.customer.balance < 0
                        ? 'text-[var(--dk-success)]'
                        : 'text-[var(--dk-foreground)]'
                  "
                >
                  {{ formatPersianCurrency(Math.abs(history.customer.balance)) }}
                  {{ $t(configurationStore.currencyLabelKey) }}
                  <span class="text-sm font-normal">
                    ({{
                      history.customer.balance > 0
                        ? $t('customers.ledger.debtorLabel')
                        : history.customer.balance < 0
                          ? $t('customers.ledger.creditorLabel')
                          : $t('customers.ledger.settledLabel')
                    }})
                  </span>
                </div>
              </div>
            </div>
          </UCard>

          <UForm
            :state="formState"
            :validate="() => validateWithZodSchema(customerLedgerAdjustmentSchema, buildAdjustmentPayload(), t)"
            class="grid grid-cols-1 md:grid-cols-3 gap-3 items-start border border-[var(--dk-border)] rounded-xl p-4 w-full min-w-0"
            @submit="handleAddAdjustment"
          >
            <UFormField name="entryKind" :label="$t('common.labels.status')" class="min-w-0">
              <USelect v-model="formState.entryKind" :items="entryKindOptions" size="xl" class="w-full" />
            </UFormField>

            <CommonCurrencyInput v-model="formState.amount" name="amount" :label="$t('common.labels.amount')" class="min-w-0" />

            <div class="md:pt-6 min-w-0">
              <UButton type="submit" color="primary" size="xl" block :loading="isSubmitting">
                {{ $t('common.actions.save') }}
              </UButton>
            </div>
          </UForm>

          <CustomersCustomerHistoryTabs :history="history" />

          <div class="flex justify-end border-t border-[var(--dk-border)] pt-3">
            <UButton
              variant="ghost"
              color="error"
              size="md"
              icon="i-lucide-trash-2"
              @click="isDeleteConfirmOpen = true"
            >
              {{ $t('customers.permanentDelete.button') }}
            </UButton>
          </div>
        </template>
      </div>
    </template>
  </UModal>

  <CommonConfirmDialog
    v-model:open="isDeleteConfirmOpen"
    :tier="ConfirmationTier.Keyword"
    title-key="customers.permanentDelete.title"
    description-key="customers.permanentDelete.description"
    confirm-label-key="customers.permanentDelete.button"
    :required-keyword="$t('customers.permanentDelete.confirmKeyword')"
    :is-submitting="isDeletingCustomer"
    @confirm="handleConfirmedPermanentDelete"
  />
</template>
