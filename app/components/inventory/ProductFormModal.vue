<script setup lang="ts">
import {
  UNSELECTED_OPTION_SENTINEL,
  type CategoryRecord,
  type PriceHistoryRecord,
  type ProductInput,
  type ProductRecord,
  type StockMovementRecord
} from '~/types/domain'
import { productSchema } from '~/schemas/inventory'
import { maskBarcodeValue } from '~/utils/inputMasks'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useInventory } from '~/composables/useInventory'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  open: boolean
  product: ProductRecord | null
  categories: CategoryRecord[]
  initialBarcode?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  saved: []
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const { saveProduct, listPriceHistory, listStockMovements } = useInventory()
const { notifySuccess, notifyError } = useApplicationNotifications()

const formState = reactive({
  categoryId: UNSELECTED_OPTION_SENTINEL,
  unit: t('inventory.form.unitOptions.piece'),
  sku: '',
  barcode: '',
  name: '',
  purchasePrice: 0,
  sellingPrice: 0,
  stockQuantity: 0,
  minimumStockAlert: 0
})
const attributeRows = ref<Array<{ key: string; value: string }>>([])
const priceHistory = ref<PriceHistoryRecord[]>([])
const stockMovements = ref<StockMovementRecord[]>([])
const isLoadingHistory = ref(false)
const isSubmitting = ref(false)

const categoryOptions = computed(() => [
  { label: t('inventory.form.noCategory'), value: UNSELECTED_OPTION_SENTINEL },
  ...props.categories.map((category) => ({ label: category.name, value: category.id }))
])

const profitPerUnit = computed(() => formState.sellingPrice - formState.purchasePrice)
const profitPercentage = computed(() => {
  if (formState.purchasePrice <= 0) return null
  return Math.round((profitPerUnit.value / formState.purchasePrice) * 100)
})

function buildProductPayload(): ProductInput {
  const customAttributes: Record<string, string> = {}
  for (const row of attributeRows.value) {
    const trimmedKey = row.key.trim()
    if (trimmedKey.length > 0) customAttributes[trimmedKey] = row.value.trim()
  }
  return {
    id: props.product?.id ?? null,
    categoryId:
      formState.categoryId && formState.categoryId !== UNSELECTED_OPTION_SENTINEL
        ? formState.categoryId
        : null,
    sku: formState.sku.trim() || null,
    barcode: formState.barcode.trim() || null,
    name: formState.name,
    unit: formState.unit,
    purchasePrice: formState.purchasePrice,
    sellingPrice: formState.sellingPrice,
    stockQuantity: Number(formState.stockQuantity),
    minimumStockAlert: Number(formState.minimumStockAlert),
    customAttributes
  }
}

watch(
  () => props.open,
  async (isOpen) => {
    if (!isOpen) return
    if (props.product) {
      Object.assign(formState, {
        name: props.product.name,
        categoryId: props.product.categoryId ?? UNSELECTED_OPTION_SENTINEL,
        unit: props.product.unit,
        sku: props.product.sku ?? '',
        barcode: props.product.barcode ?? '',
        purchasePrice: props.product.purchasePrice,
        sellingPrice: props.product.sellingPrice,
        stockQuantity: props.product.stockQuantity,
        minimumStockAlert: props.product.minimumStockAlert
      })
      attributeRows.value = Object.entries(props.product.customAttributes).map(([key, value]) => ({ key, value }))
      isLoadingHistory.value = true
      try {
        const [prices, movements] = await Promise.all([
          listPriceHistory(props.product.id),
          listStockMovements(props.product.id)
        ])
        priceHistory.value = prices
        stockMovements.value = movements
      } catch {
        priceHistory.value = []
        stockMovements.value = []
      } finally {
        isLoadingHistory.value = false
      }
    } else {
      Object.assign(formState, {
        name: '',
        categoryId: UNSELECTED_OPTION_SENTINEL,
        unit: t('inventory.form.unitOptions.piece'),
        sku: '',
        barcode: props.initialBarcode ?? '',
        purchasePrice: 0,
        sellingPrice: 0,
        stockQuantity: 0,
        minimumStockAlert: 0
      })
      attributeRows.value = []
      priceHistory.value = []
      stockMovements.value = []
    }
  }
)

async function handleSubmit(): Promise<void> {
  const candidate = buildProductPayload()
  if (!productSchema.safeParse(candidate).success) return
  isSubmitting.value = true
  try {
    await saveProduct(candidate)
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
      <div class="w-full min-w-0 p-6 flex flex-col gap-5 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto overflow-x-hidden">
        <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3 min-w-0">
          <div class="flex items-center gap-2.5 min-w-0">
            <UIcon name="i-lucide-package-plus" class="w-6 h-6 text-[var(--dk-primary)] shrink-0" />
            <h3 class="text-xl font-bold truncate">
              {{ props.product ? $t('inventory.editProduct') : $t('inventory.addProduct') }}
            </h3>
          </div>
          <UButton variant="ghost" color="neutral" icon="i-lucide-x" class="shrink-0" :aria-label="$t('common.actions.close')" @click="emit('update:open', false)" />
        </div>

        <UForm
          :state="formState"
          :validate="() => validateWithZodSchema(productSchema, buildProductPayload(), t)"
          class="flex flex-col gap-5 w-full min-w-0"
          @submit="handleSubmit"
        >
          <div class="grid grid-cols-1 md:grid-cols-2 gap-4 p-4 rounded-2xl border border-[var(--dk-border)] bg-[var(--dk-surface-elevated)]">
            <div class="md:col-span-2 text-sm font-bold text-[var(--dk-primary)] flex items-center gap-1.5">
              <UIcon name="i-lucide-tag" class="w-4 h-4" />
              {{ $t('inventory.form.sections.basic') }}
            </div>
            <UFormField name="name" :label="$t('inventory.form.nameLabel')" class="min-w-0" required>
              <UInput v-model="formState.name" size="xl" :placeholder="$t('inventory.form.namePlaceholder')" class="w-full" />
            </UFormField>
            <UFormField name="categoryId" :label="$t('inventory.form.categoryLabel')" class="min-w-0">
              <USelect v-model="formState.categoryId" :items="categoryOptions" size="xl" class="w-full" />
            </UFormField>
            <InventoryProductUnitSelector v-model="formState.unit" />
          </div>

          <div class="grid grid-cols-1 md:grid-cols-2 gap-4 items-start p-4 rounded-2xl border border-[var(--dk-border)] bg-[var(--dk-surface-elevated)]">
            <div class="md:col-span-2 flex flex-wrap items-center justify-between gap-2">
              <span class="text-sm font-bold text-[var(--dk-primary)] flex items-center gap-1.5">
                <UIcon name="i-lucide-banknote" class="w-4 h-4" />
                {{ $t('inventory.form.sections.pricing') }}
              </span>
              <UBadge :color="profitPerUnit >= 0 ? 'success' : 'error'" variant="subtle" size="md" class="dk-tabular-numbers">
                {{ $t('inventory.form.profitMarginLabel') }}: {{ formatPersianCurrency(profitPerUnit) }} {{ $t(configurationStore.currencyLabelKey) }}
                <span v-if="profitPercentage !== null">
                  {{ $t('inventory.form.profitPercentage', { value: formatPersianDigits(profitPercentage) }) }}
                </span>
              </UBadge>
            </div>
            <CommonCurrencyInput v-model="formState.purchasePrice" name="purchasePrice" :label="$t('inventory.form.purchasePriceLabel')" class="min-w-0" />
            <CommonCurrencyInput v-model="formState.sellingPrice" name="sellingPrice" :label="$t('inventory.form.sellingPriceLabel')" class="min-w-0" />
          </div>

          <div class="grid grid-cols-1 md:grid-cols-2 gap-4 p-4 rounded-2xl border border-[var(--dk-border)] bg-[var(--dk-surface-elevated)]">
            <div class="md:col-span-2 text-sm font-bold text-[var(--dk-primary)] flex items-center gap-1.5">
              <UIcon name="i-lucide-boxes" class="w-4 h-4" />
              {{ $t('inventory.form.sections.stockAndCodes') }}
            </div>
            <UFormField name="stockQuantity" :label="$t('inventory.form.stockQuantityLabel')" class="min-w-0">
              <UInputNumber v-model="formState.stockQuantity" :min="0" :step="1" size="xl" class="w-full dk-tabular-numbers" />
            </UFormField>
            <UFormField name="minimumStockAlert" :label="$t('inventory.form.minimumAlertLabel')" class="min-w-0">
              <UInputNumber v-model="formState.minimumStockAlert" :min="0" :step="1" size="xl" class="w-full dk-tabular-numbers" />
            </UFormField>
            <UFormField name="barcode" :label="$t('inventory.form.barcodeLabel')" class="min-w-0">
              <UInput :model-value="formState.barcode" size="xl" dir="ltr" icon="i-lucide-scan-barcode" data-allow-barcode="true" class="w-full dk-tabular-numbers" @update:model-value="formState.barcode = maskBarcodeValue(String($event))" />
            </UFormField>
            <UFormField name="sku" :label="$t('inventory.form.skuLabel')" class="min-w-0">
              <UInput v-model="formState.sku" size="xl" dir="ltr" icon="i-lucide-hash" class="w-full dk-tabular-numbers" />
            </UFormField>
          </div>

          <InventoryProductCustomAttributesEditor v-model="attributeRows" />
          <InventoryProductPriceHistoryList v-if="props.product" :entries="priceHistory" :is-loading="isLoadingHistory" />
          <InventoryProductStockHistoryList v-if="props.product" :movements="stockMovements" :is-loading="isLoadingHistory" />

          <div class="flex justify-end gap-3 pt-4 border-t border-[var(--dk-border)]">
            <UButton type="button" variant="outline" color="neutral" size="lg" @click="emit('update:open', false)">
              {{ $t('common.actions.cancel') }}
            </UButton>
            <UButton type="submit" color="primary" size="lg" icon="i-lucide-check" :loading="isSubmitting">
              {{ $t('common.actions.save') }}
            </UButton>
          </div>
        </UForm>
      </div>
    </template>
  </UModal>
</template>
