<script setup lang="ts">
import type { SaleRecord } from '~/types/domain'
import { saleReturnSchema } from '~/schemas/sales'
import { useSales } from '~/composables/useSales'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  open: boolean
  sale: SaleRecord | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  returned: []
}>()

const configurationStore = useShopConfigurationStore()
const { createSaleReturn } = useSales()
const { notifySuccess, notifyError } = useApplicationNotifications()

const returnQuantities = ref<Record<string, number>>({})
const notes = ref('')
const isSubmitting = ref(false)

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen && props.sale) {
      const initial: Record<string, number> = {}
      for (const item of props.sale.items) {
        initial[item.id] = 0
      }
      returnQuantities.value = initial
      notes.value = ''
    }
  }
)

const totalRefundAmount = computed(() => {
  if (!props.sale) return 0
  return props.sale.items.reduce((sum, item) => {
    const qty = returnQuantities.value[item.id] ?? 0
    return sum + Math.round(qty * item.unitSellingPrice)
  }, 0)
})

const hasReturnItems = computed(() =>
  Object.values(returnQuantities.value).some((qty) => qty > 0)
)

async function handleSubmit(): Promise<void> {
  if (!props.sale) return
  const items = props.sale.items
    .filter((item) => (returnQuantities.value[item.id] ?? 0) > 0)
    .map((item) => ({
      saleItemId: item.id,
      quantity: Number(returnQuantities.value[item.id] ?? 0)
    }))

  const payload = {
    saleId: props.sale.id,
    items,
    notes: notes.value.trim() || null
  }
  const parsed = saleReturnSchema.safeParse(payload)
  if (!parsed.success) return

  isSubmitting.value = true
  try {
    await createSaleReturn(parsed.data)
    notifySuccess('sales.partialReturn.successToast')
    emit('returned')
    emit('update:open', false)
  } catch (error) {
    notifyError(error)
  } finally {
    isSubmitting.value = false
  }
}
</script>

<template>
  <UModal :open="props.open" class="max-w-2xl" @update:open="emit('update:open', $event)">
    <template #content>
      <div
        v-if="props.sale"
        class="w-full min-w-0 p-6 flex flex-col gap-5 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto"
      >
        <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3">
          <div>
            <h3 class="text-xl font-bold">{{ $t('sales.partialReturn.title') }}</h3>
            <p class="text-sm text-[var(--dk-muted)] dk-tabular-numbers">
              {{ $t('sales.invoicePrefix') }} {{ formatPersianDigits(props.sale.invoiceNumber) }}
            </p>
          </div>
          <UButton variant="ghost" color="neutral" icon="i-lucide-x" :aria-label="$t('common.actions.close')" @click="emit('update:open', false)" />
        </div>

        <div class="flex flex-col gap-2">
          <div
            v-for="item in props.sale.items"
            :key="item.id"
            class="flex flex-wrap items-center justify-between gap-3 p-3 rounded-xl bg-[var(--dk-surface-elevated)] dk-tabular-numbers"
          >
            <div class="min-w-0 flex-1">
              <div class="font-semibold">{{ item.productNameSnapshot }}</div>
              <div class="text-xs text-[var(--dk-muted)]">
                {{ formatPersianDigits(item.quantity) }} × {{ formatPersianCurrency(item.unitSellingPrice) }}
              </div>
            </div>
            <div class="w-32">
              <UInputNumber
                v-model="returnQuantities[item.id]"
                :min="0"
                :max="item.quantity"
                :step="1"
                :step-snapping="false"
                size="lg"
                class="w-full"
              />
            </div>
          </div>
        </div>

        <UFormField :label="$t('common.labels.notes')">
          <UInput v-model="notes" size="xl" class="w-full" />
        </UFormField>

        <div class="flex items-center justify-between border-t border-[var(--dk-border)] pt-3 dk-tabular-numbers">
          <span class="font-semibold">{{ $t('sales.partialReturn.refundTotalLabel') }}</span>
          <span class="text-lg font-bold text-[var(--dk-primary)]">
            {{ formatPersianCurrency(totalRefundAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
          </span>
        </div>

        <div class="flex justify-end gap-2">
          <UButton variant="outline" color="neutral" size="lg" @click="emit('update:open', false)">
            {{ $t('common.actions.cancel') }}
          </UButton>
          <UButton color="primary" size="lg" :loading="isSubmitting" :disabled="!hasReturnItems" @click="handleSubmit">
            {{ $t('common.actions.confirm') }}
          </UButton>
        </div>
      </div>
    </template>
  </UModal>
</template>
