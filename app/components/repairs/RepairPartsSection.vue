<script setup lang="ts">
import type { ProductRecord, RepairPartInput, RepairPartRecord } from '~/types/domain'
import { repairPartSchema } from '~/schemas/repairs'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  ticketId: string
  parts: RepairPartRecord[]
  products: ProductRecord[]
  isClosed: boolean
  isUpdating: boolean
}>()

const emit = defineEmits<{
  attach: [payload: RepairPartInput]
  remove: [partId: string]
}>()

const { t } = useI18n()

const partFormState = reactive({
  productId: props.products[0]?.id ?? '',
  quantity: 1
})

watch(
  () => props.products,
  (products) => {
    if (!partFormState.productId && products[0]) {
      partFormState.productId = products[0].id
    }
  },
  { immediate: true }
)

const productOptions = computed(() =>
  props.products.map((product) => ({
    label: `${product.name} (${formatPersianCurrency(product.sellingPrice)})`,
    value: product.id
  }))
)

function buildPartPayload(): RepairPartInput {
  return {
    repairTicketId: props.ticketId,
    productId: partFormState.productId,
    quantity: Number(partFormState.quantity)
  }
}

function handleAttach(): void {
  const candidate = buildPartPayload()
  const parsed = repairPartSchema.safeParse(candidate)
  if (!parsed.success) {
    return
  }
  emit('attach', parsed.data)
}
</script>

<template>
  <div class="flex flex-col gap-3 border-t border-[var(--dk-border)] pt-4 min-w-0">
    <h4 class="text-base font-bold">{{ $t('repairs.details.partsTitle') }}</h4>

    <UForm
      v-if="!props.isClosed"
      :state="partFormState"
      :validate="() => validateWithZodSchema(repairPartSchema, buildPartPayload(), t)"
      class="grid grid-cols-1 sm:grid-cols-12 gap-2 items-start w-full min-w-0"
      @submit="handleAttach"
    >
      <UFormField name="productId" :label="$t('repairs.details.addPartLabel')" class="sm:col-span-6 min-w-0">
        <USelect v-model="partFormState.productId" :items="productOptions" size="lg" class="w-full" />
      </UFormField>
      <UFormField name="quantity" :label="$t('common.labels.count')" class="sm:col-span-3 min-w-0">
        <UInputNumber
          v-model="partFormState.quantity"
          :min="1"
          :step="1"
          :step-snapping="false"
          size="lg"
          class="w-full dk-tabular-numbers"
        />
      </UFormField>
      <div class="sm:col-span-3 sm:pt-6 min-w-0">
        <UButton type="submit" color="primary" size="lg" block :loading="props.isUpdating">
          {{ $t('common.actions.add') }}
        </UButton>
      </div>
    </UForm>

    <div v-if="props.parts.length > 0" class="flex flex-col gap-1.5 min-w-0">
      <div
        v-for="part in props.parts"
        :key="part.id"
        class="flex flex-wrap items-center justify-between gap-2 p-3 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
      >
        <span>{{ part.productNameSnapshot }} × {{ formatPersianDigits(part.quantity) }}</span>
        <div class="flex items-center gap-3">
          <span>{{ formatPersianCurrency(part.unitSellingPrice * part.quantity) }}</span>
          <UButton
            v-if="!props.isClosed"
            variant="ghost"
            color="error"
            size="sm"
            icon="i-lucide-trash-2"
            :aria-label="$t('repairs.details.removePartLabel')"
            :title="$t('repairs.details.removePartLabel')"
            :disabled="props.isUpdating"
            @click="emit('remove', part.id)"
          />
        </div>
      </div>
    </div>
  </div>
</template>
