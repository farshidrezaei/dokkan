import type {
  CashflowPeriod,
  CashflowReport,
  DashboardSummary,
  ExpenseInput,
  ExpenseRecord
} from '~/types/domain'
import { invokeBackendCommand, isTauriRuntime } from '~/composables/useTauriCommands'

export function useReports() {
  const dashboardSummary = ref<DashboardSummary | null>(null)
  const cashflowReport = ref<CashflowReport | null>(null)
  const expenses = ref<ExpenseRecord[]>([])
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

  async function loadReports(period: CashflowPeriod): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      const [report, loadedExpenses] = await Promise.all([
        invokeBackendCommand<CashflowReport>('get_cashflow_report', { period }),
        invokeBackendCommand<ExpenseRecord[]>('list_expenses', { limit: 100 })
      ])
      cashflowReport.value = report
      expenses.value = loadedExpenses
    } finally {
      isLoading.value = false
    }
  }

  async function createExpense(input: ExpenseInput, period: CashflowPeriod): Promise<ExpenseRecord> {
    const created = await invokeBackendCommand<ExpenseRecord>('create_expense', { input })
    await loadReports(period)
    return created
  }

  async function deleteExpense(expenseId: string, period: CashflowPeriod): Promise<void> {
    await invokeBackendCommand<void>('delete_expense', { expenseId })
    await loadReports(period)
  }

  return {
    dashboardSummary,
    cashflowReport,
    expenses,
    isLoading,
    loadDashboardSummary,
    loadReports,
    createExpense,
    deleteExpense
  }
}
