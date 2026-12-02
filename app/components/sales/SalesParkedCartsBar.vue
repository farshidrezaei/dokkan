<script setup lang="ts">
import type { SalesCartLineItem } from './SalesCartPanel.vue'
import { formatPersianDigits } from '~/utils/persianNumbers'

export interface ParkedCartSnapshot {
  id: string
  label: string
  items: SalesCartLineItem[]
  discountAmount: number
  customerId: string
}

defineProps<{
  parkedCarts: ParkedCartSnapshot[]
  canParkCurrent: boolean
}>()

const emit = defineEmits<{
  parkCurrent: []
  restoreCart: [cartId: string]
  discardCart: [cartId: string]
}>()
</script>

<template>
  <div v-if="canParkCurrent || parkedCarts.length > 0" class="flex flex-wrap items-center gap-2">
    <UButton
      v-if="canParkCurrent"
      variant="outline"
      color="neutral"
      size="md"
      icon="i-lucide-pause-circle"
      @click="emit('parkCurrent')"
    >
      {{ $t('sales.parkedCarts.parkButton') }}
    </UButton>

    <div
      v-for="cart in parkedCarts"
      :key="cart.id"
      class="flex items-center gap-1.5 px-3 py-1.5 rounded-xl border border-[var(--dk-border)] bg-[var(--dk-surface)] text-sm"
    >
      <span class="font-semibold">{{ cart.label }}</span>
      <UBadge color="primary" variant="subtle" size="xs" class="dk-tabular-numbers">
        {{ $t('sales.parkedCarts.itemCount', { count: formatPersianDigits(cart.items.length) }) }}
      </UBadge>
      <UButton variant="soft" color="primary" size="xs" @click="emit('restoreCart', cart.id)">
        {{ $t('sales.parkedCarts.restore') }}
      </UButton>
      <UButton
        variant="ghost"
        color="error"
        size="xs"
        icon="i-lucide-x"
        :aria-label="$t('common.actions.close')"
        @click="emit('discardCart', cart.id)"
      />
    </div>
  </div>
</template>
