<script setup lang="ts">
import { useCustomers } from '~/composables/useCustomers'
import { useInventory } from '~/composables/useInventory'
import { useRepairs } from '~/composables/useRepairs'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const SEARCH_RESULT_LIMIT = 5

const isOpen = defineModel<boolean>('open', { required: true })

const router = useRouter()
const configurationStore = useShopConfigurationStore()
const { products, searchProducts } = useInventory()
const { customers, searchCustomers } = useCustomers()
const { tickets, searchTickets } = useRepairs()

const query = ref('')

watch(isOpen, (opened) => {
  if (opened) {
    query.value = ''
    products.value = []
    customers.value = []
    tickets.value = []
  }
})

watch(query, async (rawQuery) => {
  const trimmed = rawQuery.trim()
  if (!trimmed) {
    products.value = []
    customers.value = []
    tickets.value = []
    return
  }

  await Promise.all([
    searchProducts({
      includeArchived: false,
      searchQuery: trimmed,
      categoryId: null,
      onlyStalePrices: false,
      onlyLowStock: false,
      inStockOnly: false,
      limit: SEARCH_RESULT_LIMIT,
      offset: 0
    }),
    searchCustomers({
      includeArchived: false,
      searchQuery: trimmed,
      debtorsOnly: false,
      limit: SEARCH_RESULT_LIMIT,
      offset: 0
    }),
    configurationStore.configuration.hasRepairsModule
      ? searchTickets({
          searchQuery: trimmed,
          status: null,
          limit: SEARCH_RESULT_LIMIT,
          offset: 0
        })
      : Promise.resolve()
  ])
})

async function navigateTo(routePath: string): Promise<void> {
  isOpen.value = false
  await router.push(routePath)
}
</script>

<template>
  <UModal v-model:open="isOpen" class="max-w-2xl">
    <template #content>
      <div class="w-full min-w-0 p-5 flex flex-col gap-4 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[80vh] overflow-y-auto">
        <div class="flex items-center justify-between gap-2 border-b border-[var(--dk-border)] pb-3">
          <h3 class="text-lg font-bold">{{ $t('globalSearch.title') }}</h3>
          <UButton variant="ghost" color="neutral" icon="i-lucide-x" :aria-label="$t('common.actions.close')" @click="isOpen = false" />
        </div>

        <UInput
          v-model="query"
          size="xl"
          icon="i-lucide-search"
          autofocus
          :placeholder="$t('globalSearch.placeholder')"
          class="w-full"
        />

        <p v-if="!query.trim()" class="text-sm text-[var(--dk-muted)] text-center py-6">
          {{ $t('globalSearch.emptyHint') }}
        </p>

        <div v-else class="flex flex-col gap-4">
          <div v-if="products.length > 0" class="flex flex-col gap-1.5">
            <div class="text-xs font-bold text-[var(--dk-muted)]">{{ $t('globalSearch.productsSection') }}</div>
            <button
              v-for="product in products"
              :key="product.id"
              type="button"
              class="flex items-center justify-between gap-2 p-3 rounded-xl bg-[var(--dk-surface-elevated)] hover:border-[var(--dk-primary)] border border-transparent text-start transition-colors"
              @click="navigateTo('/inventory')"
            >
              <span class="font-semibold">{{ product.name }}</span>
              <span class="text-sm dk-tabular-numbers text-[var(--dk-primary)]">
                {{ formatPersianCurrency(product.sellingPrice) }}
              </span>
            </button>
          </div>

          <div v-if="customers.length > 0" class="flex flex-col gap-1.5">
            <div class="text-xs font-bold text-[var(--dk-muted)]">{{ $t('globalSearch.customersSection') }}</div>
            <button
              v-for="customer in customers"
              :key="customer.id"
              type="button"
              class="flex items-center justify-between gap-2 p-3 rounded-xl bg-[var(--dk-surface-elevated)] hover:border-[var(--dk-primary)] border border-transparent text-start transition-colors"
              @click="navigateTo('/customers')"
            >
              <span class="font-semibold">{{ customer.fullName }}</span>
              <span class="text-sm dk-tabular-numbers text-[var(--dk-muted)]">
                {{ formatPersianDigits(customer.phoneNumber) }}
              </span>
            </button>
          </div>

          <div v-if="tickets.length > 0" class="flex flex-col gap-1.5">
            <div class="text-xs font-bold text-[var(--dk-muted)]">{{ $t('globalSearch.repairsSection') }}</div>
            <button
              v-for="ticket in tickets"
              :key="ticket.id"
              type="button"
              class="flex items-center justify-between gap-2 p-3 rounded-xl bg-[var(--dk-surface-elevated)] hover:border-[var(--dk-primary)] border border-transparent text-start transition-colors"
              @click="navigateTo('/repairs')"
            >
              <span class="font-semibold dk-tabular-numbers">
                {{ $t('repairs.ticketPrefix') }} {{ formatPersianDigits(ticket.ticketNumber) }} — {{ ticket.deviceName }}
              </span>
              <span class="text-sm text-[var(--dk-muted)]">{{ ticket.customerName }}</span>
            </button>
          </div>

          <UEmpty
            v-if="products.length === 0 && customers.length === 0 && tickets.length === 0"
            icon="i-lucide-search-x"
            :title="$t('common.empty.noResults')"
            variant="subtle"
          />
        </div>
      </div>
    </template>
  </UModal>
</template>
