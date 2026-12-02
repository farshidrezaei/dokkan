<script setup lang="ts">
import type { SalesCartLineItem } from './SalesCartPanel.vue'

defineProps<{
  line: SalesCartLineItem
}>()

const emit = defineEmits<{
  remove: []
}>()
</script>

<template>
  <div class="p-3 rounded-xl bg-[var(--dk-surface-elevated)] flex flex-col gap-2 dk-tabular-numbers">
    <div class="flex items-center justify-between gap-2 min-w-0">
      <div class="font-semibold truncate flex-1 min-w-0">{{ line.product.name }}</div>
      <UButton
        type="button"
        variant="ghost"
        color="error"
        size="sm"
        icon="i-lucide-trash-2"
        class="shrink-0"
        :aria-label="$t('sales.removeLineLabel')"
        :title="$t('sales.removeLineLabel')"
        @click="emit('remove')"
      />
    </div>
    <div class="grid grid-cols-2 gap-2 items-center">
      <div class="flex flex-col gap-1 min-w-0">
        <span class="text-xs text-[var(--dk-muted)]">{{ $t('common.labels.count') }}</span>
        <UInputNumber
          v-model="line.quantity"
          :min="line.product.stockQuantity >= 1 ? 1 : 0.1"
          :max="line.product.stockQuantity"
          :step="1"
          :step-snapping="false"
          size="sm"
          class="w-full"
        />
      </div>
      <div class="flex flex-col gap-1 min-w-0">
        <span class="text-xs text-[var(--dk-muted)]">{{ $t('sales.unitPriceLabel') }}</span>
        <UInputNumber v-model="line.unitSellingPrice" :min="0" :step="1000" size="sm" class="w-full" />
      </div>
    </div>
  </div>
</template>
