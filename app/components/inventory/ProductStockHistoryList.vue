<script setup lang="ts">
import type { StockMovementRecord } from '~/types/domain'
import { formatIsoToJalaliDate } from '~/utils/customerLedgerLabels'
import { formatPersianDigits } from '~/utils/persianNumbers'

defineProps<{
  movements: StockMovementRecord[]
  isLoading: boolean
}>()

function formatSignedDelta(delta: number): string {
  const prefix = delta > 0 ? '+' : ''
  return `${prefix}${formatPersianDigits(delta)}`
}
</script>

<template>
  <div class="md:col-span-2 min-w-0 flex flex-col gap-2 border-t border-[var(--dk-border)] pt-4">
    <span class="text-base font-semibold">{{ $t('inventory.stockMovementsTitle') }}</span>
    <div v-if="isLoading" class="flex flex-col gap-2">
      <USkeleton class="h-9 w-full" />
      <USkeleton class="h-9 w-full" />
    </div>
    <UEmpty
      v-else-if="movements.length === 0"
      icon="i-lucide-history"
      :title="$t('common.empty.noResults')"
      variant="subtle"
    />
    <div v-else class="flex flex-col gap-1.5 max-h-40 overflow-y-auto overflow-x-hidden">
      <div
        v-for="entry in movements"
        :key="entry.id"
        class="flex flex-wrap items-center justify-between gap-2 px-3 py-2 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
      >
        <div class="flex items-center gap-2">
          <UBadge :color="entry.quantityDelta >= 0 ? 'success' : 'warning'" variant="subtle" size="sm">
            {{ $t(`inventory.stockMovements.${entry.movementKind}`) }}
          </UBadge>
          <span class="text-xs text-[var(--dk-muted)]">{{ formatIsoToJalaliDate(entry.createdAt) }}</span>
        </div>
        <div class="flex items-center gap-3 font-semibold">
          <span :class="entry.quantityDelta >= 0 ? 'text-[var(--dk-success)]' : 'text-[var(--dk-danger)]'">
            {{ formatSignedDelta(entry.quantityDelta) }}
          </span>
          <span class="text-xs text-[var(--dk-muted)]">
            ← {{ formatPersianDigits(entry.quantityAfter) }}
          </span>
        </div>
      </div>
    </div>
  </div>
</template>
