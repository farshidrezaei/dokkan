<script setup lang="ts">
import { renameCategorySchema } from '~/schemas/inventory'
import { validateWithZodSchema } from '~/utils/zodFormValidation'

const props = defineProps<{
  open: boolean
  categoryId: string
  initialName: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { categoryId: string; name: string }]
}>()

const { t } = useI18n()

const renameFormState = reactive({
  categoryId: '',
  name: ''
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      renameFormState.categoryId = props.categoryId
      renameFormState.name = props.initialName
    }
  }
)

function handleRenameSubmit(): void {
  const parsed = renameCategorySchema.safeParse(renameFormState)
  if (!parsed.success) return
  emit('submit', parsed.data)
  emit('update:open', false)
}
</script>

<template>
  <UModal :open="props.open" class="max-w-md" @update:open="emit('update:open', $event)">
    <template #content>
      <div class="w-full min-w-0 p-6 flex flex-col gap-4 bg-[var(--dk-surface)] text-[var(--dk-foreground)] overflow-x-hidden">
        <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3">
          <h3 class="text-lg font-bold">{{ $t('inventory.categoriesTab.renameTitle') }}</h3>
          <UButton
            variant="ghost"
            color="neutral"
            icon="i-lucide-x"
            :aria-label="$t('common.actions.close')"
            @click="emit('update:open', false)"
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
            <UButton color="neutral" variant="outline" size="lg" @click="emit('update:open', false)">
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
</template>
