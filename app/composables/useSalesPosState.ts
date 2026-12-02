import { PaymentMethod, UNSELECTED_OPTION_SENTINEL, type ProductRecord } from '~/types/domain'
import type {
  SalesCartLineItem,
  SalesCheckoutFormState
} from '~/components/sales/SalesCartPanel.vue'
import type { ParkedCartSnapshot } from '~/components/sales/SalesParkedCartsBar.vue'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { formatPersianDigits } from '~/utils/persianNumbers'

export function useSalesPosState() {
  const { notifyError } = useApplicationNotifications()

  const cartItems = ref<SalesCartLineItem[]>([])
  const parkedCarts = ref<ParkedCartSnapshot[]>([])
  const checkoutFormState = reactive<SalesCheckoutFormState>({
    customerId: UNSELECTED_OPTION_SENTINEL,
    paymentMethod: PaymentMethod.Cash,
    discountAmount: 0,
    paidAmount: 0,
    isSplitPayment: false,
    cashPaidAmount: 0,
    cardPaidAmount: 0
  })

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
    checkoutFormState.paidAmount = method === PaymentMethod.CreditLedger ? 0 : total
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
      cashPaidAmount: checkoutFormState.isSplitPayment ? checkoutFormState.cashPaidAmount : null,
      cardPaidAmount: checkoutFormState.isSplitPayment ? checkoutFormState.cardPaidAmount : null,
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

  function resetCart(): void {
    cartItems.value = []
    checkoutFormState.discountAmount = 0
    checkoutFormState.paidAmount = 0
    checkoutFormState.isSplitPayment = false
    checkoutFormState.cashPaidAmount = 0
    checkoutFormState.cardPaidAmount = 0
    checkoutFormState.customerId = UNSELECTED_OPTION_SENTINEL
  }

  function parkCurrentCart(): void {
    if (cartItems.value.length === 0) return
    parkedCarts.value.push({
      id: `${Date.now()}`,
      label: `#${formatPersianDigits(parkedCarts.value.length + 1)}`,
      items: [...cartItems.value],
      discountAmount: checkoutFormState.discountAmount,
      customerId: checkoutFormState.customerId
    })
    resetCart()
  }

  function restoreParkedCart(cartId: string): void {
    const target = parkedCarts.value.find((c) => c.id === cartId)
    if (!target) return
    cartItems.value = [...target.items]
    checkoutFormState.discountAmount = target.discountAmount
    checkoutFormState.customerId = target.customerId
    parkedCarts.value = parkedCarts.value.filter((c) => c.id !== cartId)
  }

  function discardParkedCart(cartId: string): void {
    parkedCarts.value = parkedCarts.value.filter((c) => c.id !== cartId)
  }

  return {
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
  }
}
