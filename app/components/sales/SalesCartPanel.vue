<script setup lang="ts">
import { PaymentMethod, UNSELECTED_OPTION_SENTINEL, type ProductRecord } from '~/types/domain'
import { createSaleSchema } from '~/schemas/sales'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import type { CustomerSearchOption } from '~/utils/customerOptions'

export interface SalesCartLineItem {
  product: ProductRecord
  quantity: number
  unitSellingPrice: number
}

export interface SalesCheckoutFormState {
  customerId: string
  paymentMethod: PaymentMethod
  discountAmount: number
  paidAmount: number
  isSplitPayment: boolean
  cashPaidAmount: number
  cardPaidAmount: number
}

const props = defineProps<{
  cartItems: SalesCartLineItem[]
  checkoutFormState: SalesCheckoutFormState
  customerOptions: CustomerSearchOption[]
  paymentMethodOptions: Array<{ label: string; value: PaymentMethod }>
  subtotalAmount: number
  totalPayableAmount: number
  remainingCreditAmount: number
  changeDueAmount: number
  isSubmitting: boolean
  buildSalePayload: () => unknown
}>()

const emit = defineEmits<{
  'remove-line': [productId: string]
  checkout: [shouldPrintAfterSave: boolean]
}>()

const { t } = useI18n()
useShopConfigurationStore()

const isWalkInSale = ref(true)

watch(
  [() => props.checkoutFormState.isSplitPayment, () => props.checkoutFormState.cashPaidAmount, () => props.checkoutFormState.cardPaidAmount],
  ([isSplit, cash, card]) => {
    if (isSplit) {
      props.checkoutFormState.paidAmount = Math.max(0, cash) + Math.max(0, card)
    }
  }
)

const selectedCustomerValue = computed<string | undefined>({
  get: () =>
    props.checkoutFormState.customerId &&
    props.checkoutFormState.customerId !== UNSELECTED_OPTION_SENTINEL
      ? props.checkoutFormState.customerId
      : undefined,
  set: (value) => {
    props.checkoutFormState.customerId = value || UNSELECTED_OPTION_SENTINEL
  }
})

watch(
  () => props.checkoutFormState.paymentMethod,
  (method) => {
    if (method === PaymentMethod.CreditLedger) {
      isWalkInSale.value = false
    }
  }
)

watch(isWalkInSale, (walkIn) => {
  if (walkIn) {
    props.checkoutFormState.customerId = UNSELECTED_OPTION_SENTINEL
  }
})

watch(
  () => props.cartItems.length,
  (length) => {
    if (length === 0) {
      isWalkInSale.value = props.checkoutFormState.paymentMethod !== PaymentMethod.CreditLedger
    }
  }
)
</script>

<template>
  <UCard class="lg:col-span-5 min-w-0">
    <template #header>
      <h2 class="text-lg font-bold">{{ $t('sales.cartTitle') }}</h2>
    </template>

    <UEmpty
      v-if="props.cartItems.length === 0"
      icon="i-lucide-shopping-cart"
      :title="$t('sales.emptyCartTitle')"
      :description="$t('sales.emptyCartDescription')"
      variant="naked"
    />

    <UForm
      v-else
      :state="props.checkoutFormState"
      :validate="() => validateWithZodSchema(createSaleSchema, props.buildSalePayload(), t)"
      class="flex flex-col gap-4"
      @submit="emit('checkout', false)"
    >
      <div class="flex flex-col gap-2 max-h-60 overflow-y-auto">
        <SalesCartLineRow
          v-for="line in props.cartItems"
          :key="line.product.id"
          :line="line"
          @remove="emit('remove-line', line.product.id)"
        />
      </div>

      <div class="p-3 rounded-xl border border-[var(--dk-border)] bg-[var(--dk-surface-elevated)] flex items-center justify-between gap-3">
        <span class="text-sm font-medium">{{ $t('sales.walkInQuickSaleLabel') }}</span>
        <USwitch
          v-model="isWalkInSale"
          size="lg"
          :disabled="props.checkoutFormState.paymentMethod === PaymentMethod.CreditLedger"
        />
      </div>

      <UFormField v-if="!isWalkInSale" name="customerId" :label="$t('sales.customerLabel')">
        <USelectMenu
          v-model="selectedCustomerValue"
          :items="props.customerOptions"
          value-key="value"
          :filter-fields="['label', 'searchPhone']"
          :search-input="{ placeholder: $t('customers.searchPlaceholder') }"
          :placeholder="$t('sales.selectCustomerPlaceholder')"
          clear
          size="lg"
          class="w-full"
        >
          <template #empty>
            {{ $t('common.empty.noResults') }}
          </template>
        </USelectMenu>
      </UFormField>

      <UFormField name="paymentMethod" :label="$t('sales.paymentMethodLabel')">
        <USelect
          v-model="props.checkoutFormState.paymentMethod"
          :items="props.paymentMethodOptions"
          size="lg"
          class="w-full"
        />
      </UFormField>

      <div class="p-3 rounded-xl border border-[var(--dk-border)] bg-[var(--dk-surface-elevated)] flex items-center justify-between gap-3">
        <span class="text-sm font-medium">{{ $t('sales.splitPayment.toggleLabel') }}</span>
        <USwitch v-model="props.checkoutFormState.isSplitPayment" size="lg" />
      </div>

      <div v-if="props.checkoutFormState.isSplitPayment" class="grid grid-cols-1 sm:grid-cols-2 gap-2">
        <CommonCurrencyInput
          v-model="props.checkoutFormState.cashPaidAmount"
          name="cashPaidAmount"
          :label="$t('sales.splitPayment.cashAmountLabel')"
        />
        <CommonCurrencyInput
          v-model="props.checkoutFormState.cardPaidAmount"
          name="cardPaidAmount"
          :label="$t('sales.splitPayment.cardAmountLabel')"
        />
      </div>

      <CommonCurrencyInput
        v-model="props.checkoutFormState.discountAmount"
        name="discountAmount"
        :label="$t('sales.discountLabel')"
      />
      <CommonCurrencyInput
        v-if="!props.checkoutFormState.isSplitPayment"
        v-model="props.checkoutFormState.paidAmount"
        name="paidAmount"
        :label="$t('sales.paidAmountLabel')"
      />

      <SalesCartTotals
        :subtotal-amount="props.subtotalAmount"
        :total-payable-amount="props.totalPayableAmount"
        :remaining-credit-amount="props.remainingCreditAmount"
        :change-due-amount="props.changeDueAmount"
      />

      <div class="grid grid-cols-1 sm:grid-cols-2 gap-2 pt-2">
        <UButton
          type="submit"
          color="neutral"
          variant="outline"
          size="xl"
          block
          :loading="props.isSubmitting"
        >
          {{ $t('sales.checkoutButton') }}
        </UButton>
        <UButton
          type="button"
          color="primary"
          size="xl"
          block
          icon="i-lucide-printer"
          :loading="props.isSubmitting"
          @click="emit('checkout', true)"
        >
          {{ $t('sales.checkoutAndPrintButton') }}
        </UButton>
      </div>
    </UForm>
  </UCard>
</template>
