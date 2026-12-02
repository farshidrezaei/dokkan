<script setup lang="ts">
import type { TableColumn } from '@nuxt/ui'
import { ConfirmationTier, type CategoryRecord, type ProductRecord } from '~/types/domain'
import { categorySchema, renameCategorySchema } from '~/schemas/inventory'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  categories: CategoryRecord[]
  products: ProductRecord[]
  isLoading: boolean
  isCreating: boolean
}>()

const emit = defineEmits<{
  'create-category': [name: string]
  'rename-category': [payload: { categoryId: string; name: string }]
  'delete-category': [categoryId: string]
  'select-category': [categoryId: string]
}>()

const { t } = useI18n()

const formRef = ref<{ clear?: () => void } | null>(null)
const categoryFormState = reactive({
  name: ''
})

const isRenameModalOpen = ref(false)
const renameFormState = reactive({
  categoryId: '',
  name: ''
})
const categoryIdPendingDelete = ref<string | null>(null)
const isDeleteConfirmOpen = ref(false)

const productCountByCategoryId = computed(() => {
  const counts = new Map<string, number>()
  for (const product of props.products) {
    if (!product.categoryId) {
      continue
    }
    counts.set(product.categoryId, (counts.get(product.categoryId) ?? 0) + 1)
  }
  return counts
})

const categoryColumns = computed<TableColumn<CategoryRecord>[]>(() => [
  { accessorKey: 'name', header: t('inventory.table.category') },
  {
    id: 'productCount',
    header: t('inventory.categoriesTab.productCountColumn'),
    meta: { class: { th: 'text-center', td: 'text-center dk-tabular-numbers' } }
  },
  {
    id: 'actions',
    header: t('inventory.table.actions'),
    meta: { class: { th: 'text-end', td: 'text-end' } }
  }
])

function getCategoryProductCount(categoryId: string): number {
  return productCountByCategoryId.value.get(categoryId) ?? 0
}

function handleSubmit(): void {
  const parsed = categorySchema.safeParse(categoryFormState)
  if (!parsed.success) {
    return
  }

  emit('create-category', parsed.data.name)
  categoryFormState.name = ''
  formRef.value?.clear?.()
}

function openRenameModal(category: CategoryRecord): void {
  renameFormState.categoryId = category.id
  renameFormState.name = category.name
  isRenameModalOpen.value = true
}

function handleRenameSubmit(): void {
  const parsed = renameCategorySchema.safeParse(renameFormState)
  if (!parsed.success) {
    return
  }
  emit('rename-category', parsed.data)
  isRenameModalOpen.value = false
}

function requestDeleteCategory(category: CategoryRecord): void {
  categoryIdPendingDelete.value = category.id
  isDeleteConfirmOpen.value = true
}

function handleConfirmedDelete(): void {
  if (!categoryIdPendingDelete.value) {
    return
  }
  emit('delete-category', categoryIdPendingDelete.value)
  categoryIdPendingDelete.value = null
  isDeleteConfirmOpen.value = false
}
</script>

<template>
  <div class="flex flex-col gap-5">
    <UCard>
      <div class="flex flex-col gap-4">
        <div class="flex flex-col gap-1">
          <h3 class="text-lg font-bold">{{ $t('inventory.categoriesTab.title') }}</h3>
          <p class="text-sm text-[var(--dk-muted)]">{{ $t('inventory.categoriesTab.description') }}</p>
        </div>

        <UForm
          ref="formRef"
          :state="categoryFormState"
          :validate-on="[]"
          :validate="(state) => validateWithZodSchema(categorySchema, state, t)"
          class="flex flex-col sm:flex-row gap-3 items-stretch sm:items-end"
          @submit="handleSubmit"
        >
          <UFormField
            name="name"
            :label="$t('inventory.categoriesTab.nameLabel')"
            class="flex-1 min-w-0"
            required
          >
            <UInput
              v-model="categoryFormState.name"
              size="xl"
              :placeholder="$t('inventory.categoryNamePlaceholder')"
              class="w-full"
            />
          </UFormField>

          <UButton
            type="submit"
            color="primary"
            size="xl"
            icon="i-lucide-folder-plus"
            :loading="props.isCreating"
            class="shrink-0"
          >
            {{ $t('inventory.addCategory') }}
          </UButton>
        </UForm>
      </div>
    </UCard>

    <div v-if="props.isLoading" class="flex flex-col gap-3">
      <USkeleton class="h-14 w-full rounded-xl" />
      <USkeleton class="h-14 w-full rounded-xl" />
      <USkeleton class="h-14 w-full rounded-xl" />
    </div>

    <UEmpty
      v-else-if="props.categories.length === 0"
      icon="i-lucide-folder-open"
      :title="$t('inventory.categoriesTab.emptyTitle')"
      :description="$t('inventory.categoriesTab.emptyDescription')"
    />

    <UCard v-else :ui="{ body: 'p-0 sm:p-0' }">
      <UTable :data="props.categories" :columns="categoryColumns">
        <template #name-cell="{ row }">
          <span class="font-bold text-base">{{ row.original.name }}</span>
        </template>

        <template #productCount-cell="{ row }">
          <UBadge color="neutral" variant="subtle" size="md">
            {{ formatPersianDigits(getCategoryProductCount(row.original.id)) }}
            {{ $t('inventory.categoriesTab.itemsUnit') }}
          </UBadge>
        </template>

        <template #actions-cell="{ row }">
          <div class="flex flex-wrap items-center justify-end gap-2">
            <UButton
              variant="outline"
              color="neutral"
              size="md"
              icon="i-lucide-package"
              @click="emit('select-category', row.original.id)"
            >
              {{ $t('inventory.categoriesTab.viewProducts') }}
            </UButton>
            <UButton
              variant="outline"
              color="neutral"
              size="md"
              icon="i-lucide-pencil"
              :aria-label="$t('inventory.categoriesTab.renameAction')"
              @click="openRenameModal(row.original)"
            >
              {{ $t('inventory.categoriesTab.renameAction') }}
            </UButton>
            <UButton
              variant="ghost"
              color="error"
              size="md"
              icon="i-lucide-trash-2"
              :aria-label="$t('inventory.categoriesTab.deleteAction')"
              :title="$t('inventory.categoriesTab.deleteAction')"
              @click="requestDeleteCategory(row.original)"
            />
          </div>
        </template>
      </UTable>
    </UCard>

    <UModal v-model:open="isRenameModalOpen" class="max-w-md">
      <template #content>
        <div class="w-full min-w-0 p-6 flex flex-col gap-4 bg-[var(--dk-surface)] text-[var(--dk-foreground)] overflow-x-hidden">
          <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3">
            <h3 class="text-lg font-bold">{{ $t('inventory.categoriesTab.renameTitle') }}</h3>
            <UButton
              variant="ghost"
              color="neutral"
              icon="i-lucide-x"
              :aria-label="$t('common.actions.close')"
              @click="isRenameModalOpen = false"
            />
          </div>
          <UForm
            :state="renameFormState"
            :validate="(state) => validateWithZodSchema(renameCategorySchema, state, t)"
            class="flex flex-col gap-4"
            @submit="handleRenameSubmit"
          >
            <UFormField name="name" :label="$t('inventory.categoriesTab.nameLabel')" required>
              <UInput v-model="renameFormState.name" size="xl" class="w-full" />
            </UFormField>
            <div class="flex justify-end gap-2 pt-2">
              <UButton color="neutral" variant="outline" size="lg" @click="isRenameModalOpen = false">
                {{ $t('common.actions.cancel') }}
              </UButton>
              <UButton type="submit" color="primary" size="lg">
                {{ $t('common.actions.save') }}
              </UButton>
            </div>
          </UForm>
        </div>
      </template>
    </UModal>

    <CommonConfirmDialog
      v-model:open="isDeleteConfirmOpen"
      :tier="ConfirmationTier.Standard"
      title-key="inventory.categoriesTab.deleteConfirmTitle"
      description-key="inventory.categoriesTab.deleteConfirmDescription"
      confirm-label-key="inventory.categoriesTab.deleteAction"
      @confirm="handleConfirmedDelete"
    />
  </div>
</template>
