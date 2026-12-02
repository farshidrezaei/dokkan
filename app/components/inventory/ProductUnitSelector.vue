<script setup lang="ts">
const CUSTOM_UNIT_SENTINEL = '__custom__'

const unitValue = defineModel<string>({ required: true })

const { t } = useI18n()

const presetUnits = computed(() => [
  { label: t('inventory.form.unitOptions.piece'), value: t('inventory.form.unitOptions.piece') },
  { label: t('inventory.form.unitOptions.meter'), value: t('inventory.form.unitOptions.meter') },
  { label: t('inventory.form.unitOptions.kilogram'), value: t('inventory.form.unitOptions.kilogram') },
  { label: t('inventory.form.unitOptions.pack'), value: t('inventory.form.unitOptions.pack') },
  { label: t('inventory.form.unitOptions.pair'), value: t('inventory.form.unitOptions.pair') },
  { label: t('inventory.form.unitOptions.custom'), value: CUSTOM_UNIT_SENTINEL }
])

const isPreset = computed(() =>
  presetUnits.value.some((item) => item.value !== CUSTOM_UNIT_SENTINEL && item.value === unitValue.value)
)

const selectedRadio = ref<string>(
  unitValue.value === ''
    ? t('inventory.form.unitOptions.piece')
    : isPreset.value
      ? unitValue.value
      : CUSTOM_UNIT_SENTINEL
)

watch(
  unitValue,
  (nextUnit) => {
    if (!nextUnit) {
      if (selectedRadio.value === CUSTOM_UNIT_SENTINEL) {
        return
      }
      selectedRadio.value = t('inventory.form.unitOptions.piece')
      unitValue.value = t('inventory.form.unitOptions.piece')
      return
    }
    const matchesPreset = presetUnits.value.some(
      (item) => item.value !== CUSTOM_UNIT_SENTINEL && item.value === nextUnit
    )
    selectedRadio.value = matchesPreset ? nextUnit : CUSTOM_UNIT_SENTINEL
  },
  { immediate: true }
)

function handleRadioChange(choice: string): void {
  const wasPreset = isPreset.value
  selectedRadio.value = choice
  if (choice !== CUSTOM_UNIT_SENTINEL) {
    unitValue.value = choice
  } else if (wasPreset) {
    unitValue.value = ''
  }
}
</script>

<template>
  <UFormField name="unit" :label="$t('inventory.form.unitLabel')" class="md:col-span-2 min-w-0" required>
    <div class="flex flex-col gap-2.5">
      <URadioGroup
        :model-value="selectedRadio"
        :items="presetUnits"
        orientation="horizontal"
        variant="card"
        size="md"
        class="flex-wrap"
        @update:model-value="handleRadioChange(String($event))"
      />
      <UInput
        v-if="selectedRadio === CUSTOM_UNIT_SENTINEL"
        v-model="unitValue"
        size="lg"
        :placeholder="$t('inventory.form.unitPlaceholder')"
        class="w-full sm:w-64"
      />
    </div>
  </UFormField>
</template>
