<script setup lang="ts">
import {
  UNSELECTED_OPTION_SENTINEL,
  type CategoryRecord,
  type PriceHistoryRecord,
  type ProductInput,
  type ProductRecord
} from '~/types/domain'
import { productSchema } from '~/schemas/inventory'
import { maskBarcodeValue } from '~/utils/inputMasks'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useInventory } from '~/composables/useInventory'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { formatPersianCurrency } from '~/utils/persianNumbers'
import { formatJalaliReadableDate } from '~/utils/jalaliDate'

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
const { saveProduct, listPriceHistory } = useInventory()
const { notifySuccess, notifyError } = useApplicationNotifications()

const formState = reactive({
  categoryId: UNSELECTED_OPTION_SENTINEL,
  unit: '',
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
const isLoadingHistory = ref(false)
const isSubmitting = ref(false)

const categoryOptions = computed(() => [
  { label: t('inventory.form.noCategory'), value: UNSELECTED_OPTION_SENTINEL },
  ...props.categories.map((category) => ({ label: category.name, value: category.id }))
])

function buildProductPayload(): ProductInput {
  const customAttributes: Record<string, string> = {}
  for (const row of attributeRows.value) {
    const trimmedKey = row.key.trim()
    if (trimmedKey.length > 0) {
      customAttributes[trimmedKey] = row.value.trim()
    }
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
    if (!isOpen) {
      return
    }
    if (props.product) {
      formState.name = props.product.name
      formState.categoryId = props.product.categoryId ?? UNSELECTED_OPTION_SENTINEL
      formState.unit = props.product.unit
      formState.sku = props.product.sku ?? ''
      formState.barcode = props.product.barcode ?? ''
      formState.purchasePrice = props.product.purchasePrice
      formState.sellingPrice = props.product.sellingPrice
      formState.stockQuantity = props.product.stockQuantity
      formState.minimumStockAlert = props.product.minimumStockAlert
      attributeRows.value = Object.entries(props.product.customAttributes).map(([key, value]) => ({
        key,
        value
      }))
      isLoadingHistory.value = true
      try {
        priceHistory.value = await listPriceHistory(props.product.id)
      } catch {
        priceHistory.value = []
      } finally {
        isLoadingHistory.value = false
      }
    } else {
      formState.name = ''
      formState.categoryId = UNSELECTED_OPTION_SENTINEL
      formState.unit = ''
      formState.sku = ''
      formState.barcode = props.initialBarcode ?? ''
      formState.purchasePrice = 0
      formState.sellingPrice = 0
      formState.stockQuantity = 0
      formState.minimumStockAlert = 0
      attributeRows.value = []
      priceHistory.value = []
    }
  }
)

function handleBarcodeUpdate(rawInput: string | number): void {
  formState.barcode = maskBarcodeValue(String(rawInput))
}

function addAttributeRow(): void {
  attributeRows.value.push({ key: '', value: '' })
}

function removeAttributeRow(index: number): void {
  attributeRows.value.splice(index, 1)
}

function formatDate(rawIso: string): string {
  const parsed = new Date(rawIso)
  return Number.isNaN(parsed.getTime()) ? rawIso : formatJalaliReadableDate(parsed)
}

async function handleSubmit(): Promise<void> {
  const candidate = buildProductPayload()
  const parsed = productSchema.safeParse(candidate)
  if (!parsed.success) {
    return
  }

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
      <div
        class="w-full min-w-0 p-6 flex flex-col gap-5 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto overflow-x-hidden"
      >
        <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3 min-w-0">
          <h3 class="text-xl font-bold min-w-0">
            {{ props.product ? $t('inventory.editProduct') : $t('inventory.addProduct') }}
          </h3>
          <UButton
            variant="ghost"
            color="neutral"
            icon="i-lucide-x"
            class="shrink-0"
            :aria-label="$t('common.actions.close')"
            @click="emit('update:open', false)"
          />
        </div>

        <UForm
          :state="formState"
          :validate="() => validateWithZodSchema(productSchema, buildProductPayload(), t)"
          class="grid grid-cols-1 md:grid-cols-2 gap-4 w-full min-w-0"
          @submit="handleSubmit"
        >
          <UFormField name="name" :label="$t('inventory.form.nameLabel')" class="md:col-span-2 min-w-0" required>
            <UInput
              v-model="formState.name"
              size="xl"
              :placeholder="$t('inventory.form.namePlaceholder')"
              class="w-full"
            />
          </UFormField>

          <UFormField name="categoryId" :label="$t('inventory.form.categoryLabel')" class="min-w-0">
            <USelect v-model="formState.categoryId" :items="categoryOptions" size="xl" class="w-full" />
          </UFormField>

          <UFormField name="unit" :label="$t('inventory.form.unitLabel')" class="min-w-0" required>
            <UInput
              v-model="formState.unit"
              size="xl"
              :placeholder="$t('inventory.form.unitPlaceholder')"
              class="w-full"
            />
          </UFormField>

          <UFormField name="barcode" :label="$t('inventory.form.barcodeLabel')" class="min-w-0">
            <UInput
              :model-value="formState.barcode"
              size="xl"
              dir="ltr"
              data-allow-barcode="true"
              class="w-full dk-tabular-numbers"
              @update:model-value="handleBarcodeUpdate"
            />
          </UFormField>

          <UFormField name="sku" :label="$t('inventory.form.skuLabel')" class="min-w-0">
            <UInput v-model="formState.sku" size="xl" dir="ltr" class="w-full dk-tabular-numbers" />
          </UFormField>

          <CommonCurrencyInput
            v-model="formState.purchasePrice"
            name="purchasePrice"
            :label="$t('inventory.form.purchasePriceLabel')"
            class="min-w-0"
          />

          <CommonCurrencyInput
            v-model="formState.sellingPrice"
            name="sellingPrice"
            :label="$t('inventory.form.sellingPriceLabel')"
            class="min-w-0"
          />

          <UFormField name="stockQuantity" :label="$t('inventory.form.stockQuantityLabel')" class="min-w-0">
            <UInputNumber
              v-model="formState.stockQuantity"
              :min="0"
              :step="1"
              size="xl"
              class="w-full dk-tabular-numbers"
            />
          </UFormField>

          <UFormField name="minimumStockAlert" :label="$t('inventory.form.minimumAlertLabel')" class="min-w-0">
            <UInputNumber
              v-model="formState.minimumStockAlert"
              :min="0"
              :step="1"
              size="xl"
              class="w-full dk-tabular-numbers"
            />
          </UFormField>

          <div class="md:col-span-2 min-w-0 flex flex-col gap-3 border-t border-[var(--dk-border)] pt-4">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <span class="text-base font-semibold">{{ $t('inventory.form.attributesTitle') }}</span>
              <UButton
                type="button"
                variant="outline"
                color="neutral"
                size="md"
                icon="i-lucide-plus"
                @click="addAttributeRow"
              >
                {{ $t('inventory.form.addAttribute') }}
              </UButton>
            </div>

            <div
              v-for="(row, index) in attributeRows"
              :key="index"
              class="grid grid-cols-12 gap-2 items-center min-w-0"
            >
              <UInput
                v-model="row.key"
                size="lg"
                :placeholder="$t('inventory.form.attributeKeyPlaceholder')"
                class="col-span-5 min-w-0"
              />
              <UInput
                v-model="row.value"
                size="lg"
                :placeholder="$t('inventory.form.attributeValuePlaceholder')"
                class="col-span-6 min-w-0"
              />
              <UButton
                type="button"
                variant="ghost"
                color="error"
                icon="i-lucide-trash-2"
                :aria-label="$t('inventory.form.removeAttributeLabel')"
                :title="$t('inventory.form.removeAttributeLabel')"
                class="col-span-1 justify-center min-w-0"
                @click="removeAttributeRow(index)"
              />
            </div>
          </div>

          <div v-if="props.product" class="md:col-span-2 min-w-0 flex flex-col gap-2 border-t border-[var(--dk-border)] pt-4">
            <span class="text-base font-semibold">{{ $t('inventory.priceHistoryTitle') }}</span>
            <div v-if="isLoadingHistory" class="flex flex-col gap-2">
              <USkeleton class="h-9 w-full" />
              <USkeleton class="h-9 w-full" />
            </div>
            <div v-else-if="priceHistory.length > 0" class="flex flex-col gap-1.5 max-h-40 overflow-y-auto overflow-x-hidden">
              <div
                v-for="entry in priceHistory"
                :key="entry.id"
                class="flex flex-wrap items-center justify-between gap-2 px-3 py-2 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
              >
                <span>{{ formatDate(entry.createdAt) }}</span>
                <span>
                  {{ formatPersianCurrency(entry.previousSellingPrice) }} ← {{ formatPersianCurrency(entry.newSellingPrice) }}
                </span>
              </div>
            </div>
          </div>

          <div class="md:col-span-2 flex justify-end gap-3 pt-4 border-t border-[var(--dk-border)]">
            <UButton
              type="button"
              variant="outline"
              color="neutral"
              size="lg"
              @click="emit('update:open', false)"
            >
              {{ $t('common.actions.cancel') }}
            </UButton>
            <UButton type="submit" color="primary" size="lg" :loading="isSubmitting">
              {{ $t('common.actions.save') }}
            </UButton>
          </div>
        </UForm>
      </div>
    </template>
  </UModal>
</template>
