<script setup lang="ts">
import { PaymentMethod } from '~/types/domain'
import { createSaleSchema } from '~/schemas/sales'
import { useBarcodeScanner } from '~/composables/useBarcodeScanner'
import { useInventory } from '~/composables/useInventory'
import { useCustomers } from '~/composables/useCustomers'
import { useSales } from '~/composables/useSales'
import { useSalesPosState } from '~/composables/useSalesPosState'
import { usePrintableDocument } from '~/composables/usePrintableDocument'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { buildCustomerSearchOptions } from '~/utils/customerOptions'

const CATALOG_PAGE_SIZE = 30

const { t } = useI18n()
const { categories, products, isLoading: isLoadingProducts, searchProducts, findProductByBarcode } =
  useInventory()
const { customers, refreshCustomers } = useCustomers()
const { createSale } = useSales()
const {
  cartItems,
  parkedCarts,
  checkoutFormState,
  subtotalAmount,
  totalPayableAmount,
  remainingCreditAmount,
  changeDueAmount,
  buildSalePayload,
  addProductToCart,
  removeCartLine,
  resetCart,
  parkCurrentCart,
  restoreParkedCart,
  discardParkedCart
} = useSalesPosState()
const { printSaleInvoice } = usePrintableDocument()
const { notifySuccess, notifyError } = useApplicationNotifications()

const searchQuery = ref('')
const isSubmitting = ref(false)
const isQuickAddProductOpen = ref(false)
const scannedUnknownBarcode = ref<string | null>(null)

async function loadCatalog(): Promise<void> {
  await searchProducts({
    includeArchived: false,
    searchQuery: searchQuery.value.trim() || null,
    categoryId: null,
    onlyStalePrices: false,
    onlyLowStock: false,
    inStockOnly: true,
    limit: CATALOG_PAGE_SIZE,
    offset: 0
  })
}

onMounted(() => {
  void Promise.all([loadCatalog(), refreshCustomers()])
})

watch(searchQuery, () => {
  void loadCatalog()
})

const customerOptions = computed(() => buildCustomerSearchOptions(customers.value))

const paymentMethodOptions = computed(() => [
  { label: t('sales.paymentMethods.cash'), value: PaymentMethod.Cash },
  { label: t('sales.paymentMethods.cardTransfer'), value: PaymentMethod.CardTransfer },
  { label: t('sales.paymentMethods.creditLedger'), value: PaymentMethod.CreditLedger }
])

useBarcodeScanner(async (barcodeValue) => {
  if (isQuickAddProductOpen.value) return
  const matched = await findProductByBarcode(barcodeValue)
  if (!matched) {
    scannedUnknownBarcode.value = barcodeValue
    isQuickAddProductOpen.value = true
    return
  }
  addProductToCart(matched)
})

async function handleCheckout(shouldPrintAfterSave: boolean): Promise<void> {
  const payload = buildSalePayload()
  const parsed = createSaleSchema.safeParse(payload)
  if (!parsed.success) {
    notifyError(new Error(parsed.error.issues[0]?.message ?? 'errors.validationFailure'))
    return
  }

  isSubmitting.value = true
  try {
    const savedSale = await createSale(payload)
    resetCart()
    await loadCatalog()
    notifySuccess('sales.saleCompleted')
    if (shouldPrintAfterSave) await printSaleInvoice(savedSale)
  } catch (error) {
    notifyError(error)
  } finally {
    isSubmitting.value = false
  }
}

async function handleQuickProductSaved(): Promise<void> {
  await loadCatalog()
  if (scannedUnknownBarcode.value) {
    const matched = await findProductByBarcode(scannedUnknownBarcode.value)
    if (matched && matched.stockQuantity > 0) addProductToCart(matched)
    scannedUnknownBarcode.value = null
  }
}
</script>

<template>
  <div class="flex flex-col gap-6 max-w-6xl mx-auto">
    <CommonModulePageHeader title-key="sales.title" subtitle-key="sales.barcodeHint">
      <template #actions>
        <UButton color="neutral" variant="outline" size="lg" icon="i-lucide-receipt" to="/invoices">
          {{ $t('navigation.invoices') }}
        </UButton>
      </template>
    </CommonModulePageHeader>

    <SalesParkedCartsBar
      :parked-carts="parkedCarts"
      :can-park-current="cartItems.length > 0"
      @park-current="parkCurrentCart"
      @restore-cart="restoreParkedCart"
      @discard-cart="discardParkedCart"
    />

    <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
      <SalesProductCatalog
        v-model:search-query="searchQuery"
        :products="products"
        :is-loading="isLoadingProducts"
        @select-product="addProductToCart"
      />

      <SalesCartPanel
        :cart-items="cartItems"
        :checkout-form-state="checkoutFormState"
        :customer-options="customerOptions"
        :payment-method-options="paymentMethodOptions"
        :subtotal-amount="subtotalAmount"
        :total-payable-amount="totalPayableAmount"
        :remaining-credit-amount="remainingCreditAmount"
        :change-due-amount="changeDueAmount"
        :is-submitting="isSubmitting"
        :build-sale-payload="buildSalePayload"
        @remove-line="removeCartLine"
        @checkout="handleCheckout"
      />
    </div>

    <InventoryProductFormModal
      v-model:open="isQuickAddProductOpen"
      :product="null"
      :initial-barcode="scannedUnknownBarcode"
      :categories="categories"
      @saved="handleQuickProductSaved"
    />
  </div>
</template>
