<script setup lang="ts">
import type { ExpenseRecord } from '~/types/domain'
import { expenseSchema } from '~/schemas/reports'
import { validateWithZodSchema } from '~/utils/zodFormValidation'

const props = defineProps<{
  open: boolean
  expense?: ExpenseRecord | null
  isSubmitting?: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [
    payload: {
      category: string
      title: string
      amount: number
      notes: string | null
      expenseDate: string
    }
  ]
}>()

const { t } = useI18n()

const formState = reactive({
  category: 'utilities',
  title: '',
  amount: 0,
  notes: '',
  expenseDate: new Date().toISOString().slice(0, 10)
})

const categoryOptions = computed(() => [
  { label: t('reports.expenseForm.categories.rent'), value: 'rent' },
  { label: t('reports.expenseForm.categories.utilities'), value: 'utilities' },
  { label: t('reports.expenseForm.categories.restock'), value: 'restock' },
  { label: t('reports.expenseForm.categories.tools'), value: 'tools' },
  { label: t('reports.expenseForm.categories.other'), value: 'other' }
])

function buildExpensePayload() {
  return {
    category: formState.category,
    title: formState.title,
    amount: formState.amount,
    notes: formState.notes.trim() || null,
    expenseDate: formState.expenseDate
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    if (props.expense) {
      formState.category = props.expense.category
      formState.title = props.expense.title
      formState.amount = props.expense.amount
      formState.notes = props.expense.notes ?? ''
      formState.expenseDate = props.expense.expenseDate
    } else {
      formState.category = 'utilities'
      formState.title = ''
      formState.amount = 0
      formState.notes = ''
      formState.expenseDate = new Date().toISOString().slice(0, 10)
    }
  }
)

function handleSubmit(): void {
  const candidate = buildExpensePayload()
  const parsed = expenseSchema.safeParse(candidate)
  if (!parsed.success) {
    return
  }
  emit('submit', candidate)
}
</script>

<template>
  <UModal :open="props.open" class="max-w-xl" @update:open="emit('update:open', $event)">
    <template #content>
      <div
        class="w-full min-w-0 p-6 flex flex-col gap-5 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto overflow-x-hidden"
      >
        <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3 min-w-0">
          <h3 class="text-xl font-bold min-w-0">
            {{ props.expense ? $t('reports.editExpenseTitle') : $t('reports.addExpenseButton') }}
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
          :validate="() => validateWithZodSchema(expenseSchema, buildExpensePayload(), t)"
          class="w-full min-w-0 flex flex-col gap-4"
          @submit="handleSubmit"
        >
          <UFormField name="category" :label="$t('reports.expenseForm.categoryLabel')">
            <USelect v-model="formState.category" :items="categoryOptions" size="xl" class="w-full" />
          </UFormField>

          <UFormField name="title" :label="$t('reports.expenseForm.titleLabel')" required>
            <UInput
              v-model="formState.title"
              size="xl"
              :placeholder="$t('reports.expenseForm.titlePlaceholder')"
              class="w-full"
            />
          </UFormField>

          <CommonCurrencyInput v-model="formState.amount" name="amount" :label="$t('reports.expenseForm.amountLabel')" />

          <UFormField name="expenseDate" :label="$t('reports.expenseForm.dateLabel')" required>
            <CommonJalaliDatePicker v-model="formState.expenseDate" />
          </UFormField>

          <UFormField name="notes" :label="$t('common.labels.notes')">
            <UTextarea v-model="formState.notes" :rows="2" class="w-full" />
          </UFormField>

          <div class="flex justify-end gap-3 pt-3 border-t border-[var(--dk-border)]">
            <UButton type="button" variant="outline" color="neutral" size="lg" @click="emit('update:open', false)">
              {{ $t('common.actions.cancel') }}
            </UButton>
            <UButton type="submit" color="primary" size="lg" :loading="props.isSubmitting">
              {{ $t('common.actions.save') }}
            </UButton>
          </div>
        </UForm>
      </div>
    </template>
  </UModal>
</template>
