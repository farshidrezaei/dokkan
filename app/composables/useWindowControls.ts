import { getCurrentWindow } from '@tauri-apps/api/window'
import { onBeforeUnmount, onMounted, ref } from 'vue'

function isTauriEnvironment(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

export function useWindowControls() {
  const isWindowMaximized = ref(false)
  let unlistenResize: (() => void) | null = null

  async function synchronizeMaximizedState(): Promise<void> {
    if (!isTauriEnvironment()) {
      return
    }
    try {
      isWindowMaximized.value = await getCurrentWindow().isMaximized()
    } catch {
      isWindowMaximized.value = false
    }
  }

  async function minimizeWindow(): Promise<void> {
    if (!isTauriEnvironment()) {
      return
    }
    await getCurrentWindow().minimize()
  }

  async function toggleMaximizeWindow(): Promise<void> {
    if (!isTauriEnvironment()) {
      return
    }
    const currentWindow = getCurrentWindow()
    await currentWindow.toggleMaximize()
    await synchronizeMaximizedState()
  }

  async function closeWindow(): Promise<void> {
    if (!isTauriEnvironment()) {
      return
    }
    await getCurrentWindow().close()
  }

  onMounted(async () => {
    if (!isTauriEnvironment()) {
      return
    }
    await synchronizeMaximizedState()
    unlistenResize = await getCurrentWindow().onResized(() => {
      void synchronizeMaximizedState()
    })
  })

  onBeforeUnmount(() => {
    if (unlistenResize) {
      unlistenResize()
      unlistenResize = null
    }
  })

  return {
    isWindowMaximized,
    minimizeWindow,
    toggleMaximizeWindow,
    closeWindow
  }
}
