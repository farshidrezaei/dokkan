<script setup lang="ts">
import type { TabsItem } from '@nuxt/ui'
import { CashflowPeriod, type ExpenseRecord } from '~/types/domain'
import { useReports } from '~/composables/useReports'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { downloadCsvFile } from '~/utils/csvExport'
import { formatPersianCurrency } from '~/utils/persianNumbers'
import { formatJalaliReadableDate } from '~/utils/jalaliDate'

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const {
  cashflowReport,
  expenses,
  inventoryValuation,
  topSellingProducts,
  isLoading,
  loadReports,
  createExpense,
  updateExpense,
  deleteExpense
} = useReports()
const { notifySuccess, notifyError } = useApplicationNotifications()

const CUSTOM_RANGE_TAB = 'custom'

const activeTab = ref<string>(CashflowPeriod.Daily)
const startDate = ref('')
const endDate = ref('')

const activePeriod = computed<CashflowPeriod>(() =>
  activeTab.value === CUSTOM_RANGE_TAB
    ? CashflowPeriod.Daily
    : (activeTab.value as CashflowPeriod)
)

const isCustomRangeOpen = computed(() => activeTab.value === CUSTOM_RANGE_TAB)

onMounted(() => {
  void loadReports(activePeriod.value)
})

watch(activeTab, (tab) => {
  if (tab !== CUSTOM_RANGE_TAB) {
    startDate.value = ''
    endDate.value = ''
    void loadReports(tab as CashflowPeriod)
  }
})

const periodTabs = computed<TabsItem[]>(() => [
  { value: CashflowPeriod.Daily, label: t('reports.periods.daily') },
  { value: CashflowPeriod.Weekly, label: t('reports.periods.weekly') },
  { value: CashflowPeriod.Monthly, label: t('reports.periods.monthly') },
  { value: CashflowPeriod.Yearly, label: t('reports.periods.yearly') },
  { value: CUSTOM_RANGE_TAB, label: t('reports.periods.custom') }
])

const isExpenseModalOpen = ref(false)
const editingExpense = ref<ExpenseRecord | null>(null)
const isSubmittingExpense = ref(false)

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

function openNewExpense(): void {
  editingExpense.value = null
  isExpenseModalOpen.value = true
}

function openEditExpense(expense: ExpenseRecord): void {
  editingExpense.value = expense
  isExpenseModalOpen.value = true
}

async function handleSaveExpense(payload: {
  category: string
  title: string
  amount: number
  notes: string | null
  expenseDate: string
}): Promise<void> {
  isSubmittingExpense.value = true
  try {
    if (editingExpense.value) {
      await updateExpense({ ...payload, id: editingExpense.value.id }, activePeriod.value)
    } else {
      await createExpense(payload, activePeriod.value)
    }
    isExpenseModalOpen.value = false
    editingExpense.value = null
    notifySuccess('common.notifications.saved')
  } catch (error) {
    notifyError(error)
  } finally {
    isSubmittingExpense.value = false
  }
}

function handleExportExpensesCsv(): void {
  downloadCsvFile(
    'dokkan-expenses',
    [t('reports.expenseForm.titleLabel'), t('reports.expenseForm.categoryLabel'), t('reports.expenseForm.amountLabel'), t('reports.expenseForm.dateLabel')],
    expenses.value.map((e) => [e.title, e.category, e.amount, formatDate(e.expenseDate)])
  )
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
        <UButton color="neutral" variant="outline" size="lg" icon="i-lucide-download" @click="handleExportExpensesCsv">
          {{ $t('common.actions.exportCsv') }}
        </UButton>
        <UButton color="primary" size="lg" icon="i-lucide-plus" @click="openNewExpense">
          {{ $t('reports.addExpenseButton') }}
        </UButton>
      </template>
    </CommonModulePageHeader>

    <div class="flex flex-col gap-3">
      <UTabs v-model="activeTab" :items="periodTabs" :content="false" variant="pill" size="lg" />

      <div
        v-if="isCustomRangeOpen"
        class="flex flex-wrap items-center gap-2 p-3 rounded-xl border border-[var(--dk-border)] bg-[var(--dk-surface)]"
      >
        <div class="w-44">
          <CommonJalaliDatePicker
            v-model="startDate"
            :placeholder="$t('reports.dateRange.fromLabel')"
            clearable
          />
        </div>
        <div class="w-44">
          <CommonJalaliDatePicker
            v-model="endDate"
            :placeholder="$t('reports.dateRange.toLabel')"
            clearable
          />
        </div>
        <UButton color="primary" size="lg" @click="loadReports(activePeriod, startDate, endDate)">
          {{ $t('reports.dateRange.apply') }}
        </UButton>
      </div>
    </div>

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

    <ReportsInsightsPanel :valuation="inventoryValuation" :top-products="topSellingProducts" />

    <ReportsExpensesSection
      :expenses="expenses"
      @add="openNewExpense"
      @edit="openEditExpense"
      @delete="handleDeleteExpense"
    />

    <ReportsExpenseFormModal
      v-model:open="isExpenseModalOpen"
      :expense="editingExpense"
      :is-submitting="isSubmittingExpense"
      @submit="handleSaveExpense"
    />
  </div>
</template>
