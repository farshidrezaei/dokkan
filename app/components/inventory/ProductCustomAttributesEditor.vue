<script setup lang="ts">
const attributeRows = defineModel<Array<{ key: string; value: string }>>({ required: true })

function addAttributeRow(): void {
  attributeRows.value.push({ key: '', value: '' })
}

function removeAttributeRow(index: number): void {
  attributeRows.value.splice(index, 1)
}
</script>

<template>
  <div class="md:col-span-2 min-w-0 flex flex-col gap-3 border-t border-[var(--dk-border)] pt-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <span class="text-base font-semibold">{{ $t('inventory.form.attributesTitle') }}</span>
      <UButton
        type="button"
        variant="outline"
        color="neutral"
        size="md"
        icon="i-lucide-plus"
        @click="addAttributeRow"
      >
        {{ $t('inventory.form.addAttribute') }}
      </UButton>
    </div>

    <div
      v-for="(row, index) in attributeRows"
      :key="index"
      class="grid grid-cols-12 gap-2 items-center min-w-0"
    >
      <UInput
        v-model="row.key"
        size="lg"
        :placeholder="$t('inventory.form.attributeKeyPlaceholder')"
        class="col-span-5 min-w-0"
      />
      <UInput
        v-model="row.value"
        size="lg"
        :placeholder="$t('inventory.form.attributeValuePlaceholder')"
        class="col-span-6 min-w-0"
      />
      <UButton
        type="button"
        variant="ghost"
        color="error"
        icon="i-lucide-trash-2"
        :aria-label="$t('inventory.form.removeAttributeLabel')"
        :title="$t('inventory.form.removeAttributeLabel')"
        class="col-span-1 justify-center min-w-0"
        @click="removeAttributeRow(index)"
      />
    </div>
  </div>
</template>
