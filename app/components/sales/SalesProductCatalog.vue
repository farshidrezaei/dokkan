<script setup lang="ts">
import type { ProductRecord } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  products: ProductRecord[]
  isLoading: boolean
  searchQuery: string
}>()

const emit = defineEmits<{
  'update:searchQuery': [value: string]
  'select-product': [product: ProductRecord]
}>()

const configurationStore = useShopConfigurationStore()
</script>

<template>
  <section class="lg:col-span-7 flex flex-col gap-4 min-w-0">
    <UInput
      :model-value="props.searchQuery"
      size="xl"
      icon="i-lucide-scan-barcode"
      :placeholder="$t('sales.searchProductPlaceholder')"
      class="w-full"
      @update:model-value="emit('update:searchQuery', String($event ?? ''))"
    />

    <div v-if="props.isLoading" class="grid grid-cols-1 sm:grid-cols-2 gap-3">
      <USkeleton v-for="slot in 4" :key="slot" class="h-24 w-full rounded-2xl" />
    </div>

    <UEmpty
      v-else-if="props.products.length === 0"
      icon="i-lucide-package-search"
      :title="$t('common.empty.noResults')"
    />

    <div v-else class="grid grid-cols-1 sm:grid-cols-2 gap-3 max-h-[30rem] overflow-y-auto p-0.5">
      <button
        v-for="product in props.products"
        :key="product.id"
        type="button"
        class="text-start w-full p-4 rounded-2xl border border-[var(--dk-border)] bg-[var(--dk-surface)] shadow-xs flex flex-col gap-2 cursor-pointer transition-all hover:border-[var(--dk-primary)] active:scale-[0.99] motion-reduce:transition-none motion-reduce:active:scale-100 focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--dk-primary)]"
        @click="emit('select-product', product)"
      >
        <div class="flex items-start justify-between gap-2 min-w-0">
          <span class="font-bold text-base text-[var(--dk-foreground)]">{{ product.name }}</span>
          <UBadge v-if="product.isPriceStale" color="warning" variant="subtle" size="xs" class="shrink-0">
            {{ $t('inventory.stalePriceBadge') }}
          </UBadge>
        </div>
        <div class="flex items-center justify-between gap-2 text-sm dk-tabular-numbers">
          <span class="font-bold text-[var(--dk-primary)]">
            {{ formatPersianCurrency(product.sellingPrice) }}
            {{ $t(configurationStore.currencyLabelKey) }}
          </span>
          <span class="text-[var(--dk-muted)]">
            {{ formatPersianDigits(product.stockQuantity) }} {{ product.unit }}
          </span>
        </div>
      </button>
    </div>
  </section>
</template>
