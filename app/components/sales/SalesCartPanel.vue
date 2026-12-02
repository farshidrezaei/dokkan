<script setup lang="ts">
import { PaymentMethod, UNSELECTED_OPTION_SENTINEL, type ProductRecord } from '~/types/domain'
import { createSaleSchema } from '~/schemas/sales'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'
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
const configurationStore = useShopConfigurationStore()

const isWalkInSale = ref(true)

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
        <div
          v-for="line in props.cartItems"
          :key="line.product.id"
          class="p-3 rounded-xl bg-[var(--dk-surface-elevated)] flex flex-col gap-2 dk-tabular-numbers"
        >
          <div class="flex items-center justify-between gap-2 min-w-0">
            <div class="font-semibold truncate flex-1 min-w-0">{{ line.product.name }}</div>
            <UButton
              type="button"
              variant="ghost"
              color="error"
              size="sm"
              icon="i-lucide-trash-2"
              class="shrink-0"
              :aria-label="$t('sales.removeLineLabel')"
              :title="$t('sales.removeLineLabel')"
              @click="emit('remove-line', line.product.id)"
            />
          </div>
          <div class="grid grid-cols-2 gap-2 items-center">
            <div class="flex flex-col gap-1 min-w-0">
              <span class="text-xs text-[var(--dk-muted)]">{{ $t('common.labels.count') }}</span>
              <UInputNumber
                v-model="line.quantity"
                :min="line.product.stockQuantity >= 1 ? 1 : 0.1"
                :max="line.product.stockQuantity"
                :step="1"
                :step-snapping="false"
                size="sm"
                class="w-full"
              />
            </div>
            <div class="flex flex-col gap-1 min-w-0">
              <span class="text-xs text-[var(--dk-muted)]">{{ $t('sales.unitPriceLabel') }}</span>
              <UInputNumber
                v-model="line.unitSellingPrice"
                :min="0"
                :step="1000"
                size="sm"
                class="w-full"
              />
            </div>
          </div>
        </div>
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

      <CommonCurrencyInput
        v-model="props.checkoutFormState.discountAmount"
        name="discountAmount"
        :label="$t('sales.discountLabel')"
      />
      <CommonCurrencyInput
        v-model="props.checkoutFormState.paidAmount"
        name="paidAmount"
        :label="$t('sales.paidAmountLabel')"
      />

      <div class="flex flex-col gap-1.5 border-t border-[var(--dk-border)] pt-3 dk-tabular-numbers">
        <div class="flex justify-between text-sm text-[var(--dk-muted)]">
          <span>{{ $t('sales.subtotalLabel') }}</span>
          <span>{{ formatPersianCurrency(props.subtotalAmount) }}</span>
        </div>
        <div class="flex justify-between text-lg font-bold">
          <span>{{ $t('sales.payableLabel') }}</span>
          <span class="text-[var(--dk-primary)]">
            {{ formatPersianCurrency(props.totalPayableAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
          </span>
        </div>
        <div v-if="props.remainingCreditAmount > 0" class="flex justify-between text-sm text-[var(--dk-danger)]">
          <span>{{ $t('sales.remainingCreditLabel') }}</span>
          <span>{{ formatPersianCurrency(props.remainingCreditAmount) }}</span>
        </div>
        <div v-if="props.changeDueAmount > 0" class="flex justify-between text-sm font-semibold text-[var(--dk-success)]">
          <span>{{ $t('sales.changeDueLabel') }}</span>
          <span>
            {{ formatPersianCurrency(props.changeDueAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
          </span>
        </div>
      </div>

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
