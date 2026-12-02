import type {
  CustomerHistory,
  CustomerInput,
  CustomerLedgerAdjustmentInput,
  CustomerRecord,
  CustomerSearchFilter,
  CustomerSearchResult
} from '~/types/domain'
import { invokeBackendCommand, isTauriRuntime } from '~/composables/useTauriCommands'

export function useCustomers() {
  const customers = ref<CustomerRecord[]>([])
  const totalCustomersCount = ref(0)
  const totalReceivablesAmount = ref(0)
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
      totalCustomersCount.value = customers.value.length
    } finally {
      isLoading.value = false
    }
  }

  async function searchCustomers(filter: CustomerSearchFilter): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      const result = await invokeBackendCommand<CustomerSearchResult>('search_customers', { filter })
      customers.value = result.items
      totalCustomersCount.value = result.totalCount
      totalReceivablesAmount.value = result.totalReceivables
    } finally {
      isLoading.value = false
    }
  }

  async function findCustomerByPhone(phoneNumber: string): Promise<CustomerRecord | null> {
    if (!isTauriRuntime() || !phoneNumber.trim()) {
      return null
    }
    return invokeBackendCommand<CustomerRecord | null>('find_customer_by_phone', { phoneNumber })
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

  async function permanentlyDeleteCustomer(customerId: string): Promise<void> {
    await invokeBackendCommand<void>('permanently_delete_customer', { customerId })
    await refreshCustomers()
  }

  return {
    customers,
    totalCustomersCount,
    totalReceivablesAmount,
    isLoading,
    refreshCustomers,
    searchCustomers,
    findCustomerByPhone,
    saveCustomer,
    setCustomerArchived,
    adjustCustomerLedger,
    getCustomerHistory,
    permanentlyDeleteCustomer
  }
}
