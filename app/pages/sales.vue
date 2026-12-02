<script setup lang="ts">
import {
  ConfirmationTier,
  PaymentMethod,
  UNSELECTED_OPTION_SENTINEL,
  type ProductRecord,
  type SaleRecord
} from '~/types/domain'
import { createSaleSchema } from '~/schemas/sales'
import { useBarcodeScanner } from '~/composables/useBarcodeScanner'
import { useInventory } from '~/composables/useInventory'
import { useCustomers } from '~/composables/useCustomers'
import { useSales } from '~/composables/useSales'
import { usePrintableDocument } from '~/composables/usePrintableDocument'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { buildCustomerSearchOptions } from '~/utils/customerOptions'
import type {
  SalesCartLineItem,
  SalesCheckoutFormState
} from '~/components/sales/SalesCartPanel.vue'

const { t } = useI18n()
const { products, isLoading: isLoadingProducts, refreshInventory, findProductByBarcode } =
  useInventory()
const { customers, refreshCustomers } = useCustomers()
const { recentSales, isLoading: isLoadingSales, refreshRecentSales, createSale, voidSale } =
  useSales()
const { printSaleInvoice } = usePrintableDocument()
const { notifySuccess, notifyError } = useApplicationNotifications()

const searchQuery = ref('')
const cartItems = ref<SalesCartLineItem[]>([])
const checkoutFormState = reactive<SalesCheckoutFormState>({
  customerId: UNSELECTED_OPTION_SENTINEL,
  paymentMethod: PaymentMethod.Cash,
  discountAmount: 0,
  paidAmount: 0
})
const isSubmitting = ref(false)
const saleToVoid = ref<SaleRecord | null>(null)
const isVoidConfirmOpen = ref(false)

onMounted(() => {
  void Promise.all([refreshInventory(), refreshCustomers(), refreshRecentSales()])
})

const filteredProducts = computed(() => {
  const query = searchQuery.value.trim().toLowerCase()
  return products.value.filter((product) => {
    if (product.stockQuantity <= 0) {
      return false
    }
    if (!query) {
      return true
    }
    return (
      product.name.toLowerCase().includes(query) ||
      (product.sku ?? '').toLowerCase().includes(query) ||
      (product.barcode ?? '').toLowerCase().includes(query)
    )
  })
})

const customerOptions = computed(() => buildCustomerSearchOptions(customers.value))

const paymentMethodOptions = computed(() => [
  { label: t('sales.paymentMethods.cash'), value: PaymentMethod.Cash },
  { label: t('sales.paymentMethods.cardTransfer'), value: PaymentMethod.CardTransfer },
  { label: t('sales.paymentMethods.creditLedger'), value: PaymentMethod.CreditLedger }
])

const subtotalAmount = computed(() =>
  cartItems.value.reduce(
    (sum, line) => sum + Math.round(line.quantity * line.unitSellingPrice),
    0
  )
)

const totalPayableAmount = computed(() =>
  Math.max(0, subtotalAmount.value - checkoutFormState.discountAmount)
)

watch([totalPayableAmount, () => checkoutFormState.paymentMethod], ([total, method]) => {
  if (method === PaymentMethod.CreditLedger) {
    checkoutFormState.paidAmount = 0
  } else {
    checkoutFormState.paidAmount = total
  }
})

const remainingCreditAmount = computed(() =>
  Math.max(0, totalPayableAmount.value - checkoutFormState.paidAmount)
)

const changeDueAmount = computed(() =>
  Math.max(0, checkoutFormState.paidAmount - totalPayableAmount.value)
)

function buildSalePayload() {
  const customerId =
    checkoutFormState.customerId && checkoutFormState.customerId !== UNSELECTED_OPTION_SENTINEL
      ? checkoutFormState.customerId
      : null
  return {
    customerId,
    items: cartItems.value.map((line) => ({
      productId: line.product.id,
      quantity: Number(line.quantity),
      unitSellingPrice: line.unitSellingPrice
    })),
    discountAmount: checkoutFormState.discountAmount,
    paidAmount: checkoutFormState.paidAmount,
    paymentMethod: checkoutFormState.paymentMethod,
    notes: null
  }
}

function addProductToCart(product: ProductRecord): void {
  const existing = cartItems.value.find((line) => line.product.id === product.id)
  if (existing) {
    if (existing.quantity + 1 <= product.stockQuantity) {
      existing.quantity += 1
    } else {
      notifyError({ translationKey: 'errors.insufficientStock' })
    }
    return
  }

  cartItems.value.push({
    product,
    quantity: product.stockQuantity >= 1 ? 1 : product.stockQuantity,
    unitSellingPrice: product.sellingPrice
  })
}

function removeCartLine(productId: string): void {
  cartItems.value = cartItems.value.filter((line) => line.product.id !== productId)
}

useBarcodeScanner(async (barcodeValue) => {
  const matched = await findProductByBarcode(barcodeValue)
  if (!matched) {
    notifyError({ translationKey: 'sales.barcodeNotFound' })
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
    cartItems.value = []
    checkoutFormState.discountAmount = 0
    checkoutFormState.paidAmount = 0
    checkoutFormState.customerId = UNSELECTED_OPTION_SENTINEL
    await refreshInventory()
    notifySuccess('sales.saleCompleted')
    if (shouldPrintAfterSave) {
      await printSaleInvoice(savedSale)
    }
  } catch (error) {
    notifyError(error)
  } finally {
    isSubmitting.value = false
  }
}

function requestVoidSale(sale: SaleRecord): void {
  saleToVoid.value = sale
  isVoidConfirmOpen.value = true
}

async function handleConfirmedVoidSale(): Promise<void> {
  if (!saleToVoid.value) {
    return
  }
  isSubmitting.value = true
  try {
    await voidSale(saleToVoid.value.id)
    isVoidConfirmOpen.value = false
    saleToVoid.value = null
    await refreshInventory()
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
    <CommonModulePageHeader title-key="sales.title" subtitle-key="sales.barcodeHint" />

    <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
      <SalesProductCatalog
        v-model:search-query="searchQuery"
        :products="filteredProducts"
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

    <SalesRecentInvoices
      :sales="recentSales"
      :is-loading="isLoadingSales"
      @print-sale="printSaleInvoice"
      @request-void="requestVoidSale"
    />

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
