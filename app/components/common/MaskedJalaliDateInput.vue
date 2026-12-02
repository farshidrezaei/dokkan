<script setup lang="ts">
import { formatMaskedJalaliDateDisplay } from '~/utils/inputMasks'
import {
  convertJalaliSlugToIsoDate,
  formatIsoDateToJalaliSlug
} from '~/utils/jalaliDate'

const props = defineProps<{
  modelValue: string
}>()

const emit = defineEmits<{
  'update:modelValue': [isoDate: string]
}>()

const jalaliInputText = ref('')

watch(
  () => props.modelValue,
  (isoValue) => {
    const converted = formatIsoDateToJalaliSlug(isoValue)
    if (converted && convertJalaliSlugToIsoDate(jalaliInputText.value) !== isoValue) {
      jalaliInputText.value = formatMaskedJalaliDateDisplay(converted)
    }
  },
  { immediate: true }
)

function handleUpdate(rawInput: string | number): void {
  const masked = formatMaskedJalaliDateDisplay(String(rawInput))
  jalaliInputText.value = masked
  const iso = convertJalaliSlugToIsoDate(masked)
  emit('update:modelValue', iso ?? '')
}
</script>

<template>
  <UInput
    :model-value="jalaliInputText"
    size="xl"
    inputmode="numeric"
    dir="ltr"
    icon="i-lucide-calendar"
    :placeholder="$t('common.placeholders.jalaliDate')"
    class="w-full dk-tabular-numbers"
    @update:model-value="handleUpdate"
  />
</template>
