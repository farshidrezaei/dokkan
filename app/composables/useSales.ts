import type {
  CreateSaleInput,
  CreateSaleReturnInput,
  PagedResult,
  SaleRecord,
  SaleReturnRecord
} from '~/types/domain'
import { invokeBackendCommand, isTauriRuntime } from '~/composables/useTauriCommands'

export function useSales() {
  const recentSales = ref<SaleRecord[]>([])
  const totalSalesCount = ref(0)
  const isLoading = ref(false)

  async function refreshRecentSales(limit = 50): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      recentSales.value = await invokeBackendCommand<SaleRecord[]>('list_recent_sales', { limit })
      totalSalesCount.value = recentSales.value.length
    } finally {
      isLoading.value = false
    }
  }

  async function searchSales(searchQuery: string, limit = 10, offset = 0): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      const result = await invokeBackendCommand<PagedResult<SaleRecord>>('search_sales', {
        searchQuery: searchQuery.trim() || null,
        limit,
        offset
      })
      recentSales.value = result.items
      totalSalesCount.value = result.totalCount
    } finally {
      isLoading.value = false
    }
  }

  async function createSale(input: CreateSaleInput): Promise<SaleRecord> {
    const created = await invokeBackendCommand<SaleRecord>('create_sale', { input })
    await refreshRecentSales()
    return created
  }

  async function voidSale(saleId: string): Promise<SaleRecord> {
    const voided = await invokeBackendCommand<SaleRecord>('void_sale', { saleId })
    await refreshRecentSales()
    return voided
  }

  async function createSaleReturn(input: CreateSaleReturnInput): Promise<SaleReturnRecord> {
    const record = await invokeBackendCommand<SaleReturnRecord>('create_sale_return', { input })
    await refreshRecentSales()
    return record
  }

  return {
    recentSales,
    totalSalesCount,
    isLoading,
    refreshRecentSales,
    searchSales,
    createSale,
    voidSale,
    createSaleReturn
  }
}
