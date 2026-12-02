<script setup lang="ts">
import type { ProductRecord, PurchaseInvoiceItemInput } from '~/types/domain'
import { purchaseInvoiceSchema } from '~/schemas/inventory'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useInventory } from '~/composables/useInventory'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  open: boolean
  products: ProductRecord[]
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  saved: []
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const { createPurchaseInvoice } = useInventory()
const { notifySuccess, notifyError } = useApplicationNotifications()

const formState = reactive<{
  supplierName: string
  notes: string
  selectedProductId: string
  quantity: number
  unitPurchasePrice: number
  items: PurchaseInvoiceItemInput[]
}>({
  supplierName: '',
  notes: '',
  selectedProductId: '',
  quantity: 1,
  unitPurchasePrice: 0,
  items: []
})
const isSubmitting = ref(false)

const productOptions = computed(() =>
  props.products.map((p) => ({ label: p.name, value: p.id }))
)

const totalAmount = computed(() =>
  formState.items.reduce(
    (sum, item) => sum + Math.round(item.quantity * item.unitPurchasePrice),
    0
  )
)

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      formState.supplierName = ''
      formState.notes = ''
      formState.items = []
      formState.selectedProductId = props.products[0]?.id ?? ''
      formState.quantity = 1
      formState.unitPurchasePrice = props.products[0]?.purchasePrice ?? 0
    }
  }
)

watch(
  () => formState.selectedProductId,
  (productId) => {
    const found = props.products.find((p) => p.id === productId)
    if (found) formState.unitPurchasePrice = found.purchasePrice
  }
)

function addLineItem(): void {
  if (!formState.selectedProductId || formState.quantity <= 0) return
  formState.items.push({
    productId: formState.selectedProductId,
    quantity: Number(formState.quantity),
    unitPurchasePrice: formState.unitPurchasePrice
  })
}

function removeLineItem(index: number): void {
  formState.items.splice(index, 1)
}

function productName(productId: string): string {
  return props.products.find((p) => p.id === productId)?.name ?? ''
}

function buildPayload() {
  return {
    supplierName: formState.supplierName,
    items: formState.items,
    notes: formState.notes.trim() || null
  }
}

async function handleSubmit(): Promise<void> {
  const payload = buildPayload()
  if (!purchaseInvoiceSchema.safeParse(payload).success) return
  isSubmitting.value = true
  try {
    await createPurchaseInvoice(payload)
    notifySuccess('common.notifications.saved')
    emit('saved')
    emit('update:open', false)
  } catch (error) {
    notifyError(error)
  } finally {
    isSubmitting.value = false
  }
}
</script>

<template>
  <UModal :open="props.open" class="max-w-3xl" @update:open="emit('update:open', $event)">
    <template #content>
      <div class="w-full min-w-0 p-6 flex flex-col gap-5 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto">
        <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3">
          <h3 class="text-xl font-bold">{{ $t('inventory.purchaseInvoice.title') }}</h3>
          <UButton variant="ghost" color="neutral" icon="i-lucide-x" :aria-label="$t('common.actions.close')" @click="emit('update:open', false)" />
        </div>

        <UForm
          :state="formState"
          :validate="() => validateWithZodSchema(purchaseInvoiceSchema, buildPayload(), t)"
          class="flex flex-col gap-4"
          @submit="handleSubmit"
        >
          <UFormField name="supplierName" :label="$t('inventory.purchaseInvoice.supplierLabel')" required>
            <UInput v-model="formState.supplierName" size="xl" :placeholder="$t('inventory.purchaseInvoice.supplierPlaceholder')" class="w-full" />
          </UFormField>

          <div class="grid grid-cols-1 sm:grid-cols-12 gap-3 items-start p-3 rounded-xl border border-[var(--dk-border)] bg-[var(--dk-surface-elevated)]">
            <UFormField :label="$t('inventory.purchaseInvoice.productLabel')" class="sm:col-span-8 min-w-0">
              <USelect v-model="formState.selectedProductId" :items="productOptions" size="xl" class="w-full" />
            </UFormField>
            <UFormField :label="$t('common.labels.count')" class="sm:col-span-4 min-w-0">
              <UInputNumber v-model="formState.quantity" :min="1" :step="1" size="xl" class="w-full dk-tabular-numbers" />
            </UFormField>
            <div class="sm:col-span-8 min-w-0">
              <CommonCurrencyInput v-model="formState.unitPurchasePrice" name="unitPurchasePrice" :label="$t('inventory.purchaseInvoice.unitPurchasePriceLabel')" />
            </div>
            <div class="sm:col-span-4 sm:pt-6 min-w-0">
              <UButton type="button" color="primary" variant="outline" size="xl" block icon="i-lucide-plus" @click="addLineItem">
                {{ $t('common.actions.add') }}
              </UButton>
            </div>
          </div>

          <div v-if="formState.items.length > 0" class="flex flex-col gap-1.5">
            <div
              v-for="(item, index) in formState.items"
              :key="index"
              class="flex items-center justify-between gap-2 p-3 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
            >
              <span>{{ productName(item.productId) }} × {{ formatPersianDigits(item.quantity) }}</span>
              <div class="flex items-center gap-3">
                <span class="font-bold">{{ formatPersianCurrency(Math.round(item.quantity * item.unitPurchasePrice)) }}</span>
                <UButton type="button" variant="ghost" color="error" size="sm" icon="i-lucide-trash-2" @click="removeLineItem(index)" />
              </div>
            </div>
          </div>

          <div class="flex items-center justify-between border-t border-[var(--dk-border)] pt-3 dk-tabular-numbers">
            <span class="font-semibold">{{ $t('inventory.purchaseInvoice.totalLabel') }}</span>
            <span class="text-lg font-bold text-[var(--dk-primary)]">
              {{ formatPersianCurrency(totalAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
            </span>
          </div>

          <div class="flex justify-end gap-2">
            <UButton type="button" variant="outline" color="neutral" size="lg" @click="emit('update:open', false)">
              {{ $t('common.actions.cancel') }}
            </UButton>
            <UButton type="submit" color="primary" size="lg" :loading="isSubmitting" :disabled="formState.items.length === 0">
              {{ $t('common.actions.save') }}
            </UButton>
          </div>
        </UForm>
      </div>
    </template>
  </UModal>
</template>
