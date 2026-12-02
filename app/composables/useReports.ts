import type {
  CashflowPeriod,
  CashflowReport,
  DashboardSummary,
  ExpenseInput,
  ExpenseRecord,
  InventoryValuationSummary,
  TopSellingProductStat,
  UpdateExpenseInput
} from '~/types/domain'
import { invokeBackendCommand, isTauriRuntime } from '~/composables/useTauriCommands'

export function useReports() {
  const dashboardSummary = ref<DashboardSummary | null>(null)
  const cashflowReport = ref<CashflowReport | null>(null)
  const expenses = ref<ExpenseRecord[]>([])
  const inventoryValuation = ref<InventoryValuationSummary | null>(null)
  const topSellingProducts = ref<TopSellingProductStat[]>([])
  const isLoading = ref(false)

  async function loadDashboardSummary(): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      dashboardSummary.value = await invokeBackendCommand<DashboardSummary>(
        'get_dashboard_summary'
      )
    } finally {
      isLoading.value = false
    }
  }

  async function loadReports(
    period: CashflowPeriod,
    startDate?: string | null,
    endDate?: string | null
  ): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      const [report, loadedExpenses, valuation, topProducts] = await Promise.all([
        invokeBackendCommand<CashflowReport>('get_cashflow_report', {
          period,
          startDate: startDate || null,
          endDate: endDate || null
        }),
        invokeBackendCommand<ExpenseRecord[]>('list_expenses', { limit: 100 }),
        invokeBackendCommand<InventoryValuationSummary>('get_inventory_valuation'),
        invokeBackendCommand<TopSellingProductStat[]>('list_top_selling_products', { limit: 8 })
      ])
      cashflowReport.value = report
      expenses.value = loadedExpenses
      inventoryValuation.value = valuation
      topSellingProducts.value = topProducts
    } finally {
      isLoading.value = false
    }
  }

  async function createExpense(input: ExpenseInput, period: CashflowPeriod): Promise<ExpenseRecord> {
    const created = await invokeBackendCommand<ExpenseRecord>('create_expense', { input })
    await loadReports(period)
    return created
  }

  async function updateExpense(
    input: UpdateExpenseInput,
    period: CashflowPeriod
  ): Promise<ExpenseRecord> {
    const updated = await invokeBackendCommand<ExpenseRecord>('update_expense', { input })
    await loadReports(period)
    return updated
  }

  async function deleteExpense(expenseId: string, period: CashflowPeriod): Promise<void> {
    await invokeBackendCommand<void>('delete_expense', { expenseId })
    await loadReports(period)
  }

  return {
    dashboardSummary,
    cashflowReport,
    expenses,
    inventoryValuation,
    topSellingProducts,
    isLoading,
    loadDashboardSummary,
    loadReports,
    createExpense,
    updateExpense,
    deleteExpense
  }
}
