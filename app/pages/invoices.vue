<script setup lang="ts">
import { ConfirmationTier, type SaleRecord } from '~/types/domain'
import { useSales } from '~/composables/useSales'
import { usePrintableDocument } from '~/composables/usePrintableDocument'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'

const INVOICE_PAGE_SIZE = 15

const { recentSales, totalSalesCount, isLoading, searchSales, voidSale } = useSales()
const { printSaleInvoice } = usePrintableDocument()
const { notifySuccess, notifyError } = useApplicationNotifications()

const searchQuery = ref('')
const currentPage = ref(1)
const isSubmitting = ref(false)
const saleToVoid = ref<SaleRecord | null>(null)
const isVoidConfirmOpen = ref(false)
const saleToReturn = ref<SaleRecord | null>(null)
const isReturnModalOpen = ref(false)

async function loadInvoices(): Promise<void> {
  await searchSales(
    searchQuery.value,
    INVOICE_PAGE_SIZE,
    (currentPage.value - 1) * INVOICE_PAGE_SIZE
  )
}

onMounted(() => {
  void loadInvoices()
})

watch(searchQuery, () => {
  currentPage.value = 1
  void loadInvoices()
})

watch(currentPage, () => {
  void loadInvoices()
})

async function handleConfirmedVoidSale(): Promise<void> {
  if (!saleToVoid.value) return
  isSubmitting.value = true
  try {
    await voidSale(saleToVoid.value.id)
    isVoidConfirmOpen.value = false
    saleToVoid.value = null
    await loadInvoices()
    notifySuccess('sales.saleVoided')
  } catch (error) {
    notifyError(error)
  } finally {
    isSubmitting.value = false
  }
}
</script>

<template>
  <div class="flex flex-col gap-6 max-w-6xl mx-auto">
    <CommonModulePageHeader title-key="invoices.title">
      <template #actions>
        <UButton color="primary" size="lg" icon="i-lucide-shopping-cart" to="/sales">
          {{ $t('navigation.sales') }}
        </UButton>
      </template>
    </CommonModulePageHeader>

    <SalesRecentInvoices
      v-model:page="currentPage"
      v-model:search-query="searchQuery"
      :sales="recentSales"
      :total-count="totalSalesCount"
      :is-loading="isLoading"
      @print-sale="printSaleInvoice"
      @request-void="saleToVoid = $event; isVoidConfirmOpen = true"
      @request-return="saleToReturn = $event; isReturnModalOpen = true"
    />

    <SalesSaleReturnModal v-model:open="isReturnModalOpen" :sale="saleToReturn" @returned="loadInvoices()" />

    <CommonConfirmDialog
      v-model:open="isVoidConfirmOpen"
      :tier="ConfirmationTier.Standard"
      title-key="sales.voidConfirmTitle"
      description-key="sales.voidConfirmDescription"
      confirm-label-key="sales.voidInvoiceButton"
      :is-submitting="isSubmitting"
      @confirm="handleConfirmedVoidSale"
    />
  </div>
</template>
