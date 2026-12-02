<script setup lang="ts">
import type { CustomerRecord } from '~/types/domain'
import { useCustomers } from '~/composables/useCustomers'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const configurationStore = useShopConfigurationStore()
const { customers, isLoading, refreshCustomers, setCustomerArchived } = useCustomers()
const { notifyUndoable, notifyError } = useApplicationNotifications()

const searchQuery = ref('')
const shouldShowDebtorsOnly = ref(false)
const shouldShowArchived = ref(false)
const isFormModalOpen = ref(false)
const editingCustomer = ref<CustomerRecord | null>(null)
const selectedCustomerIdForDetails = ref<string | null>(null)
const isDetailsModalOpen = ref(false)

onMounted(() => {
  void refreshCustomers(shouldShowArchived.value)
})

watch(shouldShowArchived, (value) => {
  void refreshCustomers(value)
})

const totalReceivables = computed(() =>
  customers.value.reduce((sum, customer) => sum + Math.max(0, customer.balance), 0)
)

const filteredCustomers = computed(() => {
  const query = searchQuery.value.trim().toLowerCase()
  return customers.value.filter((customer) => {
    if (shouldShowDebtorsOnly.value && customer.balance <= 0) {
      return false
    }
    if (!query) {
      return true
    }
    return (
      customer.fullName.toLowerCase().includes(query) ||
      customer.phoneNumber.toLowerCase().includes(query)
    )
  })
})

function openAddCustomer(): void {
  editingCustomer.value = null
  isFormModalOpen.value = true
}

function openEditCustomer(customer: CustomerRecord): void {
  editingCustomer.value = customer
  isFormModalOpen.value = true
}

function openCustomerDetails(customerId: string): void {
  selectedCustomerIdForDetails.value = customerId
  isDetailsModalOpen.value = true
}

async function handleToggleArchive(customer: CustomerRecord): Promise<void> {
  const nextArchived = !customer.isArchived
  try {
    await setCustomerArchived(customer.id, nextArchived)
    notifyUndoable('customers.archiveSuccess', async () => {
      await setCustomerArchived(customer.id, !nextArchived)
    })
  } catch (error) {
    notifyError(error)
  }
}
</script>

<template>
  <div class="flex flex-col gap-6 max-w-6xl mx-auto">
    <CommonModulePageHeader title-key="customers.title">
      <template #actions>
        <UButton color="primary" size="lg" icon="i-lucide-plus" @click="openAddCustomer">
          {{ $t('customers.addCustomer') }}
        </UButton>
      </template>
    </CommonModulePageHeader>

    <UCard>
      <div class="flex flex-wrap items-center justify-between gap-3">
        <span class="text-sm font-medium text-[var(--dk-muted)]">
          {{ $t('customers.totalReceivablesLabel') }}
        </span>
        <span
          class="text-xl font-bold dk-tabular-numbers"
          :class="totalReceivables > 0 ? 'text-[var(--dk-danger)]' : 'text-[var(--dk-success)]'"
        >
          {{ formatPersianCurrency(totalReceivables) }} {{ $t(configurationStore.currencyLabelKey) }}
        </span>
      </div>
    </UCard>

    <div class="flex flex-wrap items-center gap-4">
      <UInput
        v-model="searchQuery"
        size="xl"
        icon="i-lucide-search"
        :placeholder="$t('customers.searchPlaceholder')"
        class="flex-1 min-w-64"
      />
      <USwitch v-model="shouldShowDebtorsOnly" :label="$t('customers.debtorsOnlyLabel')" />
      <USwitch v-model="shouldShowArchived" :label="$t('inventory.showArchived')" />
    </div>

    <div v-if="isLoading" class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <USkeleton v-for="slot in 4" :key="slot" class="h-28 w-full rounded-xl" />
    </div>

    <UEmpty
      v-else-if="filteredCustomers.length === 0"
      icon="i-lucide-users"
      :title="$t('customers.emptyTitle')"
      :description="$t('customers.emptyDescription')"
      :actions="[{ icon: 'i-lucide-plus', label: $t('customers.addCustomer'), onClick: openAddCustomer }]"
    />

    <div v-else class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <UCard v-for="customer in filteredCustomers" :key="customer.id">
        <div class="flex flex-col justify-between gap-4 h-full">
          <div class="flex items-start justify-between gap-3">
            <div>
              <h3 class="text-lg font-bold">{{ customer.fullName }}</h3>
              <p class="text-sm text-[var(--dk-muted)] dk-tabular-numbers">
                {{ formatPersianDigits(customer.phoneNumber) }}
              </p>
            </div>
            <UBadge
              :color="customer.balance > 0 ? 'error' : customer.balance < 0 ? 'success' : 'neutral'"
              variant="subtle"
              size="md"
              class="dk-tabular-numbers"
            >
              {{ formatPersianCurrency(Math.abs(customer.balance)) }}
              {{ $t(configurationStore.currencyLabelKey) }}
            </UBadge>
          </div>

          <div class="flex items-center justify-end gap-2 border-t border-[var(--dk-border)] pt-3">
            <UButton variant="outline" color="neutral" size="md" @click="openEditCustomer(customer)">
              {{ $t('common.actions.edit') }}
            </UButton>
            <UButton color="primary" size="md" @click="openCustomerDetails(customer.id)">
              {{ $t('common.actions.details') }}
            </UButton>
            <UButton
              variant="ghost"
              color="neutral"
              size="md"
              :icon="customer.isArchived ? 'i-lucide-rotate-ccw' : 'i-lucide-archive'"
              :aria-label="customer.isArchived ? $t('common.actions.restoreArchive') : $t('common.actions.archive')"
              :title="customer.isArchived ? $t('common.actions.restoreArchive') : $t('common.actions.archive')"
              @click="handleToggleArchive(customer)"
            />
          </div>
        </div>
      </UCard>
    </div>

    <CustomersCustomerFormModal
      v-model:open="isFormModalOpen"
      :customer="editingCustomer"
      @saved="refreshCustomers(shouldShowArchived)"
    />

    <CustomersCustomerDetailsModal
      v-model:open="isDetailsModalOpen"
      :customer-id="selectedCustomerIdForDetails"
      @updated="refreshCustomers(shouldShowArchived)"
    />
  </div>
</template>
