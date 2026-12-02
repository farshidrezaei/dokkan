<script setup lang="ts">
import type { TabsItem } from '@nuxt/ui'
import { CashflowPeriod } from '~/types/domain'
import { useReports } from '~/composables/useReports'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency } from '~/utils/persianNumbers'
import { formatJalaliReadableDate } from '~/utils/jalaliDate'

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const { cashflowReport, expenses, isLoading, loadReports, createExpense, deleteExpense } =
  useReports()
const { notifySuccess, notifyError } = useApplicationNotifications()

const activePeriod = ref<CashflowPeriod>(CashflowPeriod.Daily)
const isExpenseModalOpen = ref(false)
const isSubmittingExpense = ref(false)

onMounted(() => {
  void loadReports(activePeriod.value)
})

watch(activePeriod, (period) => {
  void loadReports(period)
})

const periodTabs = computed<TabsItem[]>(() => [
  { value: CashflowPeriod.Daily, label: t('reports.periods.daily') },
  { value: CashflowPeriod.Weekly, label: t('reports.periods.weekly') },
  { value: CashflowPeriod.Monthly, label: t('reports.periods.monthly') }
])

const summaryCards = computed(() => [
  {
    key: 'sales',
    labelKey: 'reports.metrics.salesIncome',
    amount: cashflowReport.value?.totalSalesIncome ?? 0
  },
  {
    key: 'repairs',
    labelKey: 'reports.metrics.repairIncome',
    amount: cashflowReport.value?.totalRepairIncome ?? 0
  },
  {
    key: 'expenses',
    labelKey: 'reports.metrics.totalExpenses',
    amount: cashflowReport.value?.totalExpenses ?? 0
  },
  {
    key: 'profit',
    labelKey: 'reports.metrics.estimatedProfit',
    amount: cashflowReport.value?.estimatedGrossProfit ?? 0
  },
  {
    key: 'net',
    labelKey: 'reports.metrics.netCashflow',
    amount: cashflowReport.value?.netCashflow ?? 0
  }
])

async function handleCreateExpense(payload: {
  category: string
  title: string
  amount: number
  notes: string | null
  expenseDate: string
}): Promise<void> {
  isSubmittingExpense.value = true
  try {
    await createExpense(payload, activePeriod.value)
    isExpenseModalOpen.value = false
    notifySuccess('common.notifications.saved')
  } catch (error) {
    notifyError(error)
  } finally {
    isSubmittingExpense.value = false
  }
}

async function handleDeleteExpense(expenseId: string): Promise<void> {
  try {
    await deleteExpense(expenseId, activePeriod.value)
    notifySuccess('common.notifications.saved')
  } catch (error) {
    notifyError(error)
  }
}

function formatDate(rawIso: string): string {
  const parsed = new Date(rawIso)
  return Number.isNaN(parsed.getTime()) ? rawIso : formatJalaliReadableDate(parsed)
}
</script>

<template>
  <div class="flex flex-col gap-6 max-w-6xl mx-auto">
    <CommonModulePageHeader title-key="reports.title">
      <template #actions>
        <UButton color="primary" size="lg" icon="i-lucide-plus" @click="isExpenseModalOpen = true">
          {{ $t('reports.addExpenseButton') }}
        </UButton>
      </template>
    </CommonModulePageHeader>

    <UTabs
      v-model="activePeriod"
      :items="periodTabs"
      :content="false"
      variant="pill"
      size="lg"
    />

    <div v-if="isLoading" class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-4">
      <USkeleton v-for="slot in 5" :key="slot" class="h-24 w-full rounded-xl" />
    </div>

    <div v-else class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-4">
      <UCard v-for="card in summaryCards" :key="card.key">
        <div class="flex flex-col gap-2">
          <span class="text-xs text-[var(--dk-muted)]">{{ $t(card.labelKey) }}</span>
          <span class="text-xl font-bold dk-tabular-numbers">
            {{ formatPersianCurrency(card.amount) }}
            <span class="text-xs font-normal text-[var(--dk-muted)]">
              {{ $t(configurationStore.currencyLabelKey) }}
            </span>
          </span>
        </div>
      </UCard>
    </div>

    <ReportsCashflowBarChart :series="cashflowReport?.series ?? []" />

    <section class="flex flex-col gap-3">
      <h2 class="text-lg font-bold">{{ $t('reports.expensesTitle') }}</h2>

      <UEmpty
        v-if="expenses.length === 0"
        icon="i-lucide-receipt"
        :title="$t('common.empty.noResults')"
        :actions="[{ icon: 'i-lucide-plus', label: $t('reports.addExpenseButton'), onClick: () => { isExpenseModalOpen = true } }]"
      />

      <div v-else class="flex flex-col gap-2">
        <UCard v-for="expense in expenses" :key="expense.id">
          <div class="flex items-center justify-between gap-4 dk-tabular-numbers">
            <div>
              <div class="font-bold">{{ expense.title }}</div>
              <div class="text-xs text-[var(--dk-muted)]">{{ formatDate(expense.expenseDate) }}</div>
            </div>

            <div class="flex items-center gap-3">
              <span class="font-bold text-[var(--dk-danger)]">
                {{ formatPersianCurrency(expense.amount) }} {{ $t(configurationStore.currencyLabelKey) }}
              </span>
              <UButton
                variant="ghost"
                color="error"
                size="sm"
                icon="i-lucide-trash-2"
                @click="handleDeleteExpense(expense.id)"
              />
            </div>
          </div>
        </UCard>
      </div>
    </section>

    <ReportsExpenseFormModal
      v-model:open="isExpenseModalOpen"
      :is-submitting="isSubmittingExpense"
      @submit="handleCreateExpense"
    />
  </div>
</template>
