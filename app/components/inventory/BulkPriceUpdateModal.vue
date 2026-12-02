<script setup lang="ts">
import {
  ConfirmationTier,
  PriceRoundingStrategy,
  UNSELECTED_OPTION_SENTINEL,
  type BulkPricePreviewItem,
  type CategoryRecord
} from '~/types/domain'
import {
  MAXIMUM_PRICE_PERCENTAGE_CHANGE,
  MINIMUM_PRICE_PERCENTAGE_CHANGE,
  bulkPriceUpdateSchema
} from '~/schemas/inventory'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useInventory } from '~/composables/useInventory'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { formatPersianDigits } from '~/utils/persianNumbers'

const PERCENTAGE_PRESETS = [5, 10, 15, 20, 30] as const

const props = defineProps<{
  open: boolean
  categories: CategoryRecord[]
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  applied: []
}>()

const { t } = useI18n()
const { previewBulkPriceUpdate, applyBulkPriceUpdate } = useInventory()
const { notifySuccess, notifyError } = useApplicationNotifications()

const formState = reactive({
  categoryId: UNSELECTED_OPTION_SENTINEL,
  percentageChange: 15,
  roundingStrategy: PriceRoundingStrategy.Nearest5000,
  shouldOnlyUpdateStale: false
})
const previewItems = ref<BulkPricePreviewItem[]>([])
const isLoadingPreview = ref(false)
const isConfirmDialogOpen = ref(false)
const isApplying = ref(false)

const categoryOptions = computed(() => [
  { label: t('common.labels.all'), value: UNSELECTED_OPTION_SENTINEL },
  ...props.categories.map((category) => ({ label: category.name, value: category.id }))
])

const roundingOptions = computed(() => [
  { label: t('inventory.bulkModal.roundingOptions.none'), value: PriceRoundingStrategy.None },
  { label: t('inventory.bulkModal.roundingOptions.nearest1000'), value: PriceRoundingStrategy.Nearest1000 },
  { label: t('inventory.bulkModal.roundingOptions.nearest5000'), value: PriceRoundingStrategy.Nearest5000 },
  { label: t('inventory.bulkModal.roundingOptions.nearest10000'), value: PriceRoundingStrategy.Nearest10000 }
])

function buildPayload() {
  return {
    categoryId:
      formState.categoryId && formState.categoryId !== UNSELECTED_OPTION_SENTINEL
        ? formState.categoryId
        : null,
    percentageChange: Number(formState.percentageChange),
    roundingStrategy: formState.roundingStrategy,
    shouldOnlyUpdateStale: formState.shouldOnlyUpdateStale
  }
}

async function handleGeneratePreview(): Promise<void> {
  const payload = buildPayload()
  if (!bulkPriceUpdateSchema.safeParse(payload).success) return

  isLoadingPreview.value = true
  try {
    previewItems.value = await previewBulkPriceUpdate(payload)
  } catch (error) {
    notifyError(error)
  } finally {
    isLoadingPreview.value = false
  }
}

async function handleConfirmedApply(): Promise<void> {
  isApplying.value = true
  try {
    await applyBulkPriceUpdate(buildPayload())
    isConfirmDialogOpen.value = false
    notifySuccess('inventory.bulkModal.updatedToast')
    emit('applied')
    emit('update:open', false)
  } catch (error) {
    notifyError(error)
  } finally {
    isApplying.value = false
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      previewItems.value = []
      void handleGeneratePreview()
    }
  }
)
</script>

<template>
  <UModal :open="props.open" class="max-w-3xl" @update:open="emit('update:open', $event)">
    <template #content>
      <div
        class="w-full min-w-0 p-6 flex flex-col gap-5 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto overflow-x-hidden"
      >
        <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3 min-w-0">
          <div class="flex flex-col gap-0.5 min-w-0">
            <h3 class="text-xl font-bold">{{ $t('inventory.bulkModal.title') }}</h3>
            <p class="text-sm text-[var(--dk-muted)]">{{ $t('inventory.bulkModal.description') }}</p>
          </div>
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
          :validate="() => validateWithZodSchema(bulkPriceUpdateSchema, buildPayload(), t)"
          class="w-full min-w-0 flex flex-col gap-4"
          @submit="handleGeneratePreview"
        >
          <div class="grid grid-cols-1 md:grid-cols-2 gap-4 w-full min-w-0">
            <UFormField name="categoryId" :label="$t('inventory.bulkModal.categoryScopeLabel')" class="min-w-0">
              <USelect v-model="formState.categoryId" :items="categoryOptions" size="xl" class="w-full" />
            </UFormField>

            <UFormField name="roundingStrategy" :label="$t('inventory.bulkModal.roundingLabel')" class="min-w-0">
              <USelect v-model="formState.roundingStrategy" :items="roundingOptions" size="xl" class="w-full" />
            </UFormField>

            <UFormField name="percentageChange" :label="$t('inventory.bulkModal.percentageLabel')" class="md:col-span-2 min-w-0">
              <div class="flex flex-wrap items-center gap-2 min-w-0">
                <UInputNumber
                  v-model="formState.percentageChange"
                  :min="MINIMUM_PRICE_PERCENTAGE_CHANGE"
                  :max="MAXIMUM_PRICE_PERCENTAGE_CHANGE"
                  :step="0.5"
                  size="xl"
                  class="w-44 max-w-full dk-tabular-numbers"
                />
                <UButton
                  v-for="preset in PERCENTAGE_PRESETS"
                  :key="preset"
                  type="button"
                  size="lg"
                  :variant="formState.percentageChange === preset ? 'solid' : 'outline'"
                  color="primary"
                  class="dk-tabular-numbers"
                  @click="formState.percentageChange = preset"
                >
                  {{ $t('inventory.bulkModal.percentagePreset', { value: formatPersianDigits(preset) }) }}
                </UButton>
              </div>
            </UFormField>

            <UFormField name="shouldOnlyUpdateStale" class="md:col-span-2 min-w-0">
              <div class="p-3 rounded-xl border border-[var(--dk-border)] bg-[var(--dk-surface-elevated)] flex items-center justify-between gap-3 min-w-0">
                <span class="text-base">{{ $t('inventory.bulkModal.onlyStaleLabel') }}</span>
                <USwitch v-model="formState.shouldOnlyUpdateStale" size="lg" class="shrink-0" />
              </div>
            </UFormField>
          </div>

          <div class="flex justify-end">
            <UButton type="submit" variant="outline" color="primary" size="lg" icon="i-lucide-eye" :loading="isLoadingPreview">
              {{ $t('inventory.bulkModal.previewButton') }}
            </UButton>
          </div>
        </UForm>

        <InventoryBulkPricePreviewTable :items="previewItems" :is-loading="isLoadingPreview" />

        <div class="flex justify-end gap-3 pt-3 border-t border-[var(--dk-border)]">
          <UButton variant="outline" color="neutral" size="lg" @click="emit('update:open', false)">
            {{ $t('common.actions.cancel') }}
          </UButton>
          <UButton color="primary" size="lg" :disabled="previewItems.length === 0" @click="isConfirmDialogOpen = true">
            {{ $t('common.actions.confirm') }}
          </UButton>
        </div>
      </div>
    </template>
  </UModal>

  <CommonConfirmDialog
    v-model:open="isConfirmDialogOpen"
    :tier="ConfirmationTier.Hold"
    :is-danger="false"
    title-key="inventory.bulkModal.confirmTitle"
    description-key="inventory.bulkModal.confirmDescription"
    confirm-label-key="common.actions.confirm"
    :is-submitting="isApplying"
    @confirm="handleConfirmedApply"
  />
</template>
