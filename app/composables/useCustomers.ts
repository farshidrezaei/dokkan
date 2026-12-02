import type {
  CustomerHistory,
  CustomerInput,
  CustomerLedgerAdjustmentInput,
  CustomerRecord
} from '~/types/domain'
import { invokeBackendCommand, isTauriRuntime } from '~/composables/useTauriCommands'

export function useCustomers() {
  const customers = ref<CustomerRecord[]>([])
  const isLoading = ref(false)

  async function refreshCustomers(includeArchived = false): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      customers.value = await invokeBackendCommand<CustomerRecord[]>('list_customers', {
        includeArchived
      })
    } finally {
      isLoading.value = false
    }
  }

  async function saveCustomer(input: CustomerInput): Promise<CustomerRecord> {
    const saved = await invokeBackendCommand<CustomerRecord>('save_customer', { input })
    await refreshCustomers()
    return saved
  }

  async function setCustomerArchived(customerId: string, isArchived: boolean): Promise<void> {
    await invokeBackendCommand<void>('set_customer_archived', { customerId, isArchived })
    await refreshCustomers()
  }

  async function adjustCustomerLedger(
    input: CustomerLedgerAdjustmentInput
  ): Promise<CustomerRecord> {
    const updated = await invokeBackendCommand<CustomerRecord>('adjust_customer_ledger', { input })
    await refreshCustomers()
    return updated
  }

  async function getCustomerHistory(customerId: string): Promise<CustomerHistory> {
    return invokeBackendCommand<CustomerHistory>('get_customer_history', { customerId })
  }

  return {
    customers,
    isLoading,
    refreshCustomers,
    saveCustomer,
    setCustomerArchived,
    adjustCustomerLedger,
    getCustomerHistory
  }
}
