import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'

const TAURI_WEBVIEW_PRINT_COMMAND = 'plugin:webview|print'

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

export async function printActiveWebview(): Promise<void> {
  if (!isTauriRuntime()) {
    if (typeof window !== 'undefined') {
      window.print()
    }
    return
  }
  await invoke<void>(TAURI_WEBVIEW_PRINT_COMMAND)
}

export async function invokeBackendCommand<TResult>(
  commandName: string,
  payload?: Record<string, unknown>
): Promise<TResult> {
  if (!isTauriRuntime()) {
    throw {
      code: 'RUNTIME_UNAVAILABLE',
      translationKey: 'errors.desktopRuntimeRequired'
    }
  }
  return invoke<TResult>(commandName, payload)
}

export async function pickBackupDirectoryPath(): Promise<string | null> {
  if (!isTauriRuntime()) {
    return null
  }
  const selected = await open({
    directory: true,
    multiple: false
  })
  return typeof selected === 'string' ? selected : null
}

export async function pickBackupRestoreFilePath(): Promise<string | null> {
  if (!isTauriRuntime()) {
    return null
  }
  const selected = await open({
    directory: false,
    multiple: false,
    filters: [
      {
        name: 'SQLite',
        extensions: ['sqlite', 'db']
      }
    ]
  })
  return typeof selected === 'string' ? selected : null
}
