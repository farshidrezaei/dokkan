<script setup lang="ts">
import type { TableColumn } from '@nuxt/ui'
import { ConfirmationTier, type BackupRecord } from '~/types/domain'
import { useBackups } from '~/composables/useBackups'
import { useShopBootstrap } from '~/composables/useShopBootstrap'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import {
  pickBackupDirectoryPath,
  pickBackupRestoreFilePath
} from '~/composables/useTauriCommands'
import { formatPersianDigits } from '~/utils/persianNumbers'
import { formatJalaliReadableDate } from '~/utils/jalaliDate'

const BYTES_PER_KILOBYTE = 1024

const { t } = useI18n()
const { backups, isLoading, refreshBackups, createBackupNow, restoreBackupFile } = useBackups()
const { loadBootstrapState } = useShopBootstrap()
const { notifySuccess, notifyError } = useApplicationNotifications()

const isCreating = ref(false)
const isRestoring = ref(false)
const pendingRestorePath = ref<string | null>(null)
const isRestoreConfirmOpen = ref(false)

onMounted(() => {
  void refreshBackups()
})

const backupColumns = computed<TableColumn<BackupRecord>[]>(() => [
  { accessorKey: 'fileName', header: t('backup.table.fileName') },
  {
    accessorKey: 'jalaliWeekKey',
    header: t('backup.table.weekKey'),
    meta: { class: { th: 'text-center', td: 'text-center dk-tabular-numbers' } }
  },
  {
    accessorKey: 'backupKind',
    header: t('backup.table.kind'),
    meta: { class: { th: 'text-center', td: 'text-center' } }
  },
  {
    accessorKey: 'fileSizeBytes',
    header: t('backup.table.size'),
    meta: { class: { th: 'text-center', td: 'text-center dk-tabular-numbers' } }
  },
  {
    accessorKey: 'createdAt',
    header: t('backup.table.createdAt'),
    meta: { class: { th: 'text-center', td: 'text-center dk-tabular-numbers' } }
  },
  {
    id: 'actions',
    header: t('common.actions.restore'),
    meta: { class: { th: 'text-end', td: 'text-end' } }
  }
])

async function handleCreateBackupNow(): Promise<void> {
  isCreating.value = true
  try {
    await createBackupNow()
    notifySuccess('backup.createdSuccess')
  } catch (error) {
    notifyError(error)
  } finally {
    isCreating.value = false
  }
}

async function handleExportToCustomFolder(): Promise<void> {
  const chosenDirectory = await pickBackupDirectoryPath()
  if (!chosenDirectory) {
    return
  }
  isCreating.value = true
  try {
    await createBackupNow(chosenDirectory)
    notifySuccess('backup.createdSuccess')
  } catch (error) {
    notifyError(error)
  } finally {
    isCreating.value = false
  }
}

async function handlePickRestoreFile(): Promise<void> {
  const chosenFile = await pickBackupRestoreFilePath()
  if (!chosenFile) {
    return
  }
  pendingRestorePath.value = chosenFile
  isRestoreConfirmOpen.value = true
}

function requestRestoreFromRecord(filePath: string): void {
  pendingRestorePath.value = filePath
  isRestoreConfirmOpen.value = true
}

async function handleConfirmedRestore(): Promise<void> {
  if (!pendingRestorePath.value) {
    return
  }
  isRestoring.value = true
  try {
    await restoreBackupFile(pendingRestorePath.value)
    await loadBootstrapState()
    isRestoreConfirmOpen.value = false
    pendingRestorePath.value = null
    notifySuccess('backup.restoredSuccess')
  } catch (error) {
    notifyError(error)
  } finally {
    isRestoring.value = false
  }
}

function formatSizeKilobytes(bytes: number): string {
  const kilobytes = Math.max(1, Math.round(bytes / BYTES_PER_KILOBYTE))
  return formatPersianDigits(`${kilobytes} KB`)
}

function formatDate(rawIso: string): string {
  const parsed = new Date(rawIso)
  return Number.isNaN(parsed.getTime()) ? rawIso : formatJalaliReadableDate(parsed)
}
</script>

<template>
  <div class="flex flex-col gap-6 max-w-6xl mx-auto">
    <CommonModulePageHeader title-key="backup.title" subtitle-key="backup.weeklyRotationHint">
      <template #actions>
        <UButton
          variant="outline"
          color="neutral"
          size="lg"
          icon="i-lucide-folder-output"
          :loading="isCreating"
          @click="handleExportToCustomFolder"
        >
          {{ $t('backup.exportToUsb') }}
        </UButton>
        <UButton
          variant="outline"
          color="warning"
          size="lg"
          icon="i-lucide-upload"
          @click="handlePickRestoreFile"
        >
          {{ $t('backup.restoreFromFile') }}
        </UButton>
        <UButton
          color="primary"
          size="lg"
          icon="i-lucide-hard-drive-download"
          :loading="isCreating"
          @click="handleCreateBackupNow"
        >
          {{ $t('backup.createNow') }}
        </UButton>
      </template>
    </CommonModulePageHeader>

    <UAlert
      :title="$t('backup.restoreWarning')"
      color="warning"
      variant="soft"
      icon="i-lucide-shield-alert"
    />

    <div v-if="isLoading" class="flex flex-col gap-2">
      <USkeleton class="h-14 w-full rounded-xl" />
      <USkeleton class="h-14 w-full rounded-xl" />
    </div>

    <UEmpty
      v-else-if="backups.length === 0"
      icon="i-lucide-hard-drive-download"
      :title="$t('backup.emptyTitle')"
      :description="$t('backup.emptyDescription')"
      :actions="[{ icon: 'i-lucide-hard-drive-download', label: $t('backup.createNow'), onClick: handleCreateBackupNow }]"
    />

    <UCard v-else :ui="{ body: 'p-0 sm:p-0' }">
      <UTable :data="backups" :columns="backupColumns">
        <template #jalaliWeekKey-cell="{ row }">
          {{ formatPersianDigits(row.original.jalaliWeekKey) }}
        </template>

        <template #backupKind-cell="{ row }">
          <UBadge variant="subtle" color="neutral" size="sm">
            {{
              row.original.backupKind === 'weekly_auto'
                ? $t('backup.kinds.weekly_auto')
                : $t('backup.kinds.manual')
            }}
          </UBadge>
        </template>

        <template #fileSizeBytes-cell="{ row }">
          {{ formatSizeKilobytes(row.original.fileSizeBytes) }}
        </template>

        <template #createdAt-cell="{ row }">
          {{ formatDate(row.original.createdAt) }}
        </template>

        <template #actions-cell="{ row }">
          <UButton
            variant="outline"
            color="warning"
            size="md"
            @click="requestRestoreFromRecord(row.original.filePath)"
          >
            {{ $t('common.actions.restore') }}
          </UButton>
        </template>
      </UTable>
    </UCard>

    <CommonConfirmDialog
      v-model:open="isRestoreConfirmOpen"
      :tier="ConfirmationTier.Hold"
      title-key="backup.restoreConfirmTitle"
      description-key="backup.restoreConfirmDescription"
      confirm-label-key="common.actions.restore"
      :is-submitting="isRestoring"
      @confirm="handleConfirmedRestore"
    />
  </div>
</template>
