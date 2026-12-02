<script setup lang="ts">
import type { TableColumn } from '@nuxt/ui'
import type { CustomerRecord } from '~/types/domain'
import { useCustomers } from '~/composables/useCustomers'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { downloadCsvFile } from '~/utils/csvExport'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const PAGE_SIZE = 20

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const {
  customers,
  totalCustomersCount,
  totalReceivablesAmount,
  isLoading,
  searchCustomers,
  setCustomerArchived
} = useCustomers()
const { notifyUndoable, notifyError } = useApplicationNotifications()

const searchQuery = ref('')
const shouldShowDebtorsOnly = ref(false)
const shouldShowArchived = ref(false)
const currentPage = ref(1)
const isFormModalOpen = ref(false)
const editingCustomer = ref<CustomerRecord | null>(null)
const selectedCustomerIdForDetails = ref<string | null>(null)
const isDetailsModalOpen = ref(false)

async function loadFilteredCustomers(): Promise<void> {
  await searchCustomers({
    includeArchived: shouldShowArchived.value,
    searchQuery: searchQuery.value.trim() || null,
    debtorsOnly: shouldShowDebtorsOnly.value,
    limit: PAGE_SIZE,
    offset: (currentPage.value - 1) * PAGE_SIZE
  })
}

onMounted(() => {
  void loadFilteredCustomers()
})

watch([searchQuery, shouldShowDebtorsOnly, shouldShowArchived], () => {
  currentPage.value = 1
  void loadFilteredCustomers()
})

watch(currentPage, () => {
  void loadFilteredCustomers()
})

const customerColumns = computed<TableColumn<CustomerRecord>[]>(() => [
  { accessorKey: 'fullName', header: t('customers.table.customer') },
  {
    accessorKey: 'phoneNumber',
    header: t('customers.table.phone'),
    meta: { class: { td: 'dk-tabular-numbers text-[var(--dk-muted)]' } }
  },
  {
    accessorKey: 'balance',
    header: t('customers.table.balance'),
    meta: { class: { th: 'text-end', td: 'text-end dk-tabular-numbers' } }
  },
  {
    id: 'actions',
    header: t('customers.table.actions'),
    meta: { class: { th: 'text-end', td: 'text-end' } }
  }
])

function handleExportCustomersCsv(): void {
  downloadCsvFile(
    'dokkan-customers',
    [t('customers.form.fullNameLabel'), t('customers.form.phoneLabel'), t('customers.ledger.balanceLabel')],
    customers.value.map((c) => [c.fullName, c.phoneNumber, c.balance])
  )
}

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
        <UButton color="neutral" variant="outline" size="lg" icon="i-lucide-download" @click="handleExportCustomersCsv">
          {{ $t('common.actions.exportCsv') }}
        </UButton>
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
          :class="totalReceivablesAmount > 0 ? 'text-[var(--dk-danger)]' : 'text-[var(--dk-success)]'"
        >
          {{ formatPersianCurrency(totalReceivablesAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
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
      v-else-if="customers.length === 0"
      icon="i-lucide-users"
      :title="$t('customers.emptyTitle')"
      :description="$t('customers.emptyDescription')"
      :actions="[{ icon: 'i-lucide-plus', label: $t('customers.addCustomer'), onClick: openAddCustomer }]"
    />

    <UCard v-else :ui="{ body: 'p-0 sm:p-0' }">
      <UTable :data="customers" :columns="customerColumns">
        <template #fullName-cell="{ row }">
          <span class="font-bold">{{ row.original.fullName }}</span>
        </template>

        <template #phoneNumber-cell="{ row }">
          {{ formatPersianDigits(row.original.phoneNumber) }}
        </template>

        <template #balance-cell="{ row }">
          <UBadge
            :color="row.original.balance > 0 ? 'error' : row.original.balance < 0 ? 'success' : 'neutral'"
            variant="subtle"
            size="md"
          >
            {{ formatPersianCurrency(Math.abs(row.original.balance)) }}
            {{ $t(configurationStore.currencyLabelKey) }}
          </UBadge>
        </template>

        <template #actions-cell="{ row }">
          <div class="flex items-center justify-end gap-1.5">
            <UButton variant="outline" color="neutral" size="sm" @click="openEditCustomer(row.original)">
              {{ $t('common.actions.edit') }}
            </UButton>
            <UButton color="primary" size="sm" @click="openCustomerDetails(row.original.id)">
              {{ $t('common.actions.details') }}
            </UButton>
            <UButton
              variant="ghost"
              color="neutral"
              size="sm"
              :icon="row.original.isArchived ? 'i-lucide-rotate-ccw' : 'i-lucide-archive'"
              :aria-label="row.original.isArchived ? $t('common.actions.restoreArchive') : $t('common.actions.archive')"
              :title="row.original.isArchived ? $t('common.actions.restoreArchive') : $t('common.actions.archive')"
              @click="handleToggleArchive(row.original)"
            />
          </div>
        </template>
      </UTable>

      <div v-if="totalCustomersCount > PAGE_SIZE" class="flex justify-center p-3 border-t border-[var(--dk-border)]">
        <UPagination v-model:page="currentPage" :total="totalCustomersCount" :items-per-page="PAGE_SIZE" />
      </div>
    </UCard>

    <CustomersCustomerFormModal
      v-model:open="isFormModalOpen"
      :customer="editingCustomer"
      @saved="loadFilteredCustomers()"
      @select-existing="(existing) => { selectedCustomerIdForDetails = existing.id; isDetailsModalOpen = true }"
    />

    <CustomersCustomerDetailsModal
      v-model:open="isDetailsModalOpen"
      :customer-id="selectedCustomerIdForDetails"
      @updated="loadFilteredCustomers()"
    />
  </div>
</template>
