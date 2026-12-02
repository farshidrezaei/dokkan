<script setup lang="ts">
import type { TabsItem } from '@nuxt/ui'
import { SaleStatus, type CustomerHistory } from '~/types/domain'
import { customerLedgerAdjustmentSchema } from '~/schemas/customer'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useCustomers } from '~/composables/useCustomers'
import { usePrintableDocument } from '~/composables/usePrintableDocument'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'
import { formatJalaliReadableDate } from '~/utils/jalaliDate'

const enum CustomerHistoryTab {
  Ledger = 'ledger',
  Sales = 'sales',
  Repairs = 'repairs'
}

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
const { getCustomerHistory, adjustCustomerLedger } = useCustomers()
const { printCustomerStatement } = usePrintableDocument()
const { notifySuccess, notifyError } = useApplicationNotifications()

const history = ref<CustomerHistory | null>(null)
const isLoading = ref(false)
const activeHistoryTab = ref<string>(CustomerHistoryTab.Ledger)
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

const historyTabItems = computed<TabsItem[]>(() => [
  { label: t('customers.ledger.ledgerEntriesTitle'), value: CustomerHistoryTab.Ledger },
  { label: t('customers.ledger.salesHistoryTitle'), value: CustomerHistoryTab.Sales },
  { label: t('customers.ledger.repairsHistoryTitle'), value: CustomerHistoryTab.Repairs }
])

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
  if (!props.customerId) {
    return
  }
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

function formatDate(rawIso: string): string {
  const parsed = new Date(rawIso)
  return Number.isNaN(parsed.getTime()) ? rawIso : formatJalaliReadableDate(parsed)
}

function ledgerKindLabel(kind: string): string {
  if (kind === 'payment') {
    return t('customers.ledger.paymentEntry')
  }
  if (kind === 'charge') {
    return t('customers.ledger.chargeEntry')
  }
  if (kind === 'repair_credit') {
    return t('customers.ledger.repairCreditEntry')
  }
  if (kind === 'sale_credit') {
    return t('customers.ledger.saleCreditEntry')
  }
  return t('customers.ledger.saleVoidReversalEntry')
}

async function handleAddAdjustment(): Promise<void> {
  if (!props.customerId) {
    return
  }
  const candidate = buildAdjustmentPayload()
  const parsed = customerLedgerAdjustmentSchema.safeParse(candidate)
  if (!parsed.success) {
    return
  }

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

          <div class="flex flex-col gap-3 min-w-0">
            <UTabs
              v-model="activeHistoryTab"
              :items="historyTabItems"
              :content="false"
              variant="pill"
              size="md"
            />

            <template v-if="activeHistoryTab === CustomerHistoryTab.Ledger">
              <UEmpty
                v-if="history.ledgerEntries.length === 0"
                icon="i-lucide-receipt"
                :title="$t('common.empty.noResults')"
                variant="subtle"
              />
              <div v-else class="flex flex-col gap-1.5 max-h-56 overflow-y-auto overflow-x-hidden">
                <div
                  v-for="entry in history.ledgerEntries"
                  :key="entry.id"
                  class="flex flex-wrap items-center justify-between gap-2 p-3 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
                >
                  <span>{{ ledgerKindLabel(entry.entryKind) }} — {{ formatDate(entry.createdAt) }}</span>
                  <span class="font-bold">
                    {{ formatPersianCurrency(entry.amount) }} {{ $t(configurationStore.currencyLabelKey) }}
                  </span>
                </div>
              </div>
            </template>

            <template v-else-if="activeHistoryTab === CustomerHistoryTab.Sales">
              <UEmpty
                v-if="history.recentSales.length === 0"
                icon="i-lucide-shopping-bag"
                :title="$t('common.empty.noResults')"
                variant="subtle"
              />
              <div v-else class="flex flex-col gap-1.5 max-h-56 overflow-y-auto overflow-x-hidden">
                <div
                  v-for="sale in history.recentSales"
                  :key="sale.id"
                  class="flex flex-wrap items-center justify-between gap-2 p-3 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
                >
                  <div class="flex items-center gap-2">
                    <span class="font-semibold">{{ $t('sales.invoicePrefix') }} {{ formatPersianDigits(sale.invoiceNumber) }}</span>
                    <span class="text-[var(--dk-muted)]">— {{ formatDate(sale.createdAt) }}</span>
                    <UBadge :color="sale.status === SaleStatus.Voided ? 'error' : 'success'" variant="subtle" size="sm">
                      {{ sale.status === SaleStatus.Voided ? $t('sales.statusVoided') : $t('sales.statusCompleted') }}
                    </UBadge>
                  </div>
                  <span class="font-bold">
                    {{ formatPersianCurrency(sale.totalAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
                  </span>
                </div>
              </div>
            </template>

            <template v-else>
              <UEmpty
                v-if="history.repairTickets.length === 0"
                icon="i-lucide-wrench"
                :title="$t('common.empty.noResults')"
                variant="subtle"
              />
              <div v-else class="flex flex-col gap-1.5 max-h-56 overflow-y-auto overflow-x-hidden">
                <div
                  v-for="ticket in history.repairTickets"
                  :key="ticket.id"
                  class="flex flex-wrap items-center justify-between gap-2 p-3 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
                >
                  <div class="flex items-center gap-2">
                    <span class="font-semibold">{{ $t('repairs.ticketPrefix') }} {{ formatPersianDigits(ticket.ticketNumber) }}</span>
                    <span>— {{ ticket.deviceName }}</span>
                    <span class="text-[var(--dk-muted)]">({{ formatDate(ticket.receivedAt) }})</span>
                  </div>
                  <span class="font-bold">
                    {{ formatPersianCurrency(ticket.laborFee + ticket.partsTotal) }} {{ $t(configurationStore.currencyLabelKey) }}
                  </span>
                </div>
              </div>
            </template>
          </div>
        </template>
      </div>
    </template>
  </UModal>
</template>
