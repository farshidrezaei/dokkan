import type { BackupRecord } from '~/types/domain'
import { invokeBackendCommand, isTauriRuntime } from '~/composables/useTauriCommands'

export function useBackups() {
  const backups = ref<BackupRecord[]>([])
  const isLoading = ref(false)

  async function refreshBackups(): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      backups.value = await invokeBackendCommand<BackupRecord[]>('list_backup_records')
    } finally {
      isLoading.value = false
    }
  }

  async function createBackupNow(overrideDirectory?: string): Promise<BackupRecord> {
    const created = await invokeBackendCommand<BackupRecord>('create_manual_backup', {
      overrideDirectory: overrideDirectory ?? null
    })
    await refreshBackups()
    return created
  }

  async function restoreBackupFile(backupFilePath: string): Promise<void> {
    await invokeBackendCommand<void>('restore_from_backup_file', { backupFilePath })
    await refreshBackups()
  }

  return {
    backups,
    isLoading,
    refreshBackups,
    createBackupNow,
    restoreBackupFile
  }
}
