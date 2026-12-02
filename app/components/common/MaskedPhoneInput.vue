<script setup lang="ts">
import { formatMaskedPhoneDisplay, unmaskPhoneDigits } from '~/utils/inputMasks'

const props = withDefaults(
  defineProps<{
    modelValue: string
    placeholder?: string
    isDisabled?: boolean
  }>(),
  {
    placeholder: '',
    isDisabled: false
  }
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

const maskedDisplayValue = computed(() => formatMaskedPhoneDisplay(props.modelValue))

function handleUpdate(rawInput: string | number): void {
  const cleaned = unmaskPhoneDigits(String(rawInput))
  emit('update:modelValue', cleaned)
}
</script>

<template>
  <UInput
    :model-value="maskedDisplayValue"
    :placeholder="props.placeholder"
    :disabled="props.isDisabled"
    size="xl"
    inputmode="tel"
    dir="ltr"
    icon="i-lucide-phone"
    class="w-full dk-tabular-numbers"
    @update:model-value="handleUpdate"
  />
</template>
