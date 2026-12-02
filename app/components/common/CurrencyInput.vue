<script setup lang="ts">
import {
  formatAmountInPersianWords,
  formatPersianCurrency,
  normalizeDigitsToEnglish
} from '~/utils/persianNumbers'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'

const props = withDefaults(
  defineProps<{
    modelValue: number
    label?: string
    name?: string
    placeholder?: string
    isDisabled?: boolean
  }>(),
  {
    label: undefined,
    name: undefined,
    placeholder: '',
    isDisabled: false
  }
)

const emit = defineEmits<{
  'update:modelValue': [value: number]
}>()

const configurationStore = useShopConfigurationStore()
const NON_DIGIT_PATTERN = /[^\d]/g

const displayValue = computed(() => {
  if (!Number.isFinite(props.modelValue) || props.modelValue <= 0) {
    return ''
  }
  return formatPersianCurrency(props.modelValue)
})

const amountInWords = computed(() => formatAmountInPersianWords(props.modelValue))

function handleInput(rawInput: string | number): void {
  const normalized = normalizeDigitsToEnglish(String(rawInput)).replace(NON_DIGIT_PATTERN, '')
  const parsedValue = normalized.length > 0 ? Number.parseInt(normalized, 10) : 0
  emit('update:modelValue', Number.isFinite(parsedValue) ? parsedValue : 0)
}
</script>

<template>
  <div class="flex flex-col gap-1.5">
    <UFormField :label="props.label" :name="props.name">
      <UInput
        :model-value="displayValue"
        :placeholder="props.placeholder"
        :disabled="props.isDisabled"
        size="xl"
        inputmode="numeric"
        class="w-full dk-tabular-numbers"
        @update:model-value="handleInput"
      >
        <template #trailing>
          <span class="text-sm text-[var(--dk-muted)]">
            {{ $t(configurationStore.currencyLabelKey) }}
          </span>
        </template>
      </UInput>
    </UFormField>

    <p v-if="props.modelValue > 0" class="text-sm text-[var(--dk-muted)] ps-1">
      <span class="font-medium text-[var(--dk-foreground)]">
        {{ amountInWords }} {{ $t(configurationStore.currencyLabelKey) }}
      </span>
    </p>
  </div>
</template>
