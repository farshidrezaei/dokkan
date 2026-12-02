<script setup lang="ts">
import { maskPinDigits } from '~/utils/inputMasks'

const props = withDefaults(
  defineProps<{
    modelValue: string
    placeholder?: string
    isCentered?: boolean
    shouldAutoFocus?: boolean
  }>(),
  {
    placeholder: '',
    isCentered: false,
    shouldAutoFocus: false
  }
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

const isPinVisible = ref(false)
const inputComponentRef = ref<{ inputRef?: HTMLInputElement | null } | null>(null)

function focusInput(): void {
  nextTick(() => {
    inputComponentRef.value?.inputRef?.focus()
  })
}

onMounted(() => {
  if (props.shouldAutoFocus) {
    focusInput()
  }
})

defineExpose({
  focusInput
})

function handleUpdate(rawInput: string | number): void {
  emit('update:modelValue', maskPinDigits(String(rawInput)))
}
</script>

<template>
  <UInput
    ref="inputComponentRef"
    :model-value="props.modelValue"
    :type="isPinVisible ? 'text' : 'password'"
    :placeholder="props.placeholder"
    :autofocus="props.shouldAutoFocus"
    inputmode="numeric"
    maxlength="8"
    size="xl"
    class="w-full dk-tabular-numbers"
    :ui="props.isCentered ? { base: 'text-center text-2xl tracking-widest' } : undefined"
    @update:model-value="handleUpdate"
  >
    <template #trailing>
      <UButton
        type="button"
        variant="ghost"
        color="neutral"
        size="sm"
        :icon="isPinVisible ? 'i-lucide-eye-off' : 'i-lucide-eye'"
        @click="isPinVisible = !isPinVisible"
      />
    </template>
  </UInput>
</template>
