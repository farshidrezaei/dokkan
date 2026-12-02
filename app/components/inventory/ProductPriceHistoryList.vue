<script setup lang="ts">
import type { PriceHistoryRecord } from '~/types/domain'
import { formatPersianCurrency } from '~/utils/persianNumbers'
import { formatJalaliReadableDate } from '~/utils/jalaliDate'

defineProps<{
  entries: PriceHistoryRecord[]
  isLoading: boolean
}>()

function formatDate(rawIso: string): string {
  const parsed = new Date(rawIso)
  return Number.isNaN(parsed.getTime()) ? rawIso : formatJalaliReadableDate(parsed)
}
</script>

<template>
  <div class="md:col-span-2 min-w-0 flex flex-col gap-2 border-t border-[var(--dk-border)] pt-4">
    <span class="text-base font-semibold">{{ $t('inventory.priceHistoryTitle') }}</span>
    <div v-if="isLoading" class="flex flex-col gap-2">
      <USkeleton class="h-9 w-full" />
      <USkeleton class="h-9 w-full" />
    </div>
    <div v-else-if="entries.length > 0" class="flex flex-col gap-1.5 max-h-40 overflow-y-auto overflow-x-hidden">
      <div
        v-for="entry in entries"
        :key="entry.id"
        class="flex flex-wrap items-center justify-between gap-2 px-3 py-2 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
      >
        <span>{{ formatDate(entry.createdAt) }}</span>
        <span>
          {{ formatPersianCurrency(entry.previousSellingPrice) }} ← {{ formatPersianCurrency(entry.newSellingPrice) }}
        </span>
      </div>
    </div>
  </div>
</template>
