import type { CreateSaleInput, SaleRecord } from '~/types/domain'
import { invokeBackendCommand, isTauriRuntime } from '~/composables/useTauriCommands'

export function useSales() {
  const recentSales = ref<SaleRecord[]>([])
  const isLoading = ref(false)

  async function refreshRecentSales(limit = 50): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      recentSales.value = await invokeBackendCommand<SaleRecord[]>('list_recent_sales', { limit })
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

  return {
    recentSales,
    isLoading,
    refreshRecentSales,
    createSale,
    voidSale
  }
}
