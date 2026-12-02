import type { ApplicationErrorPayload } from '~/types/domain'

export function useApplicationNotifications() {
  const toast = useToast()
  const { t } = useI18n()

  function formatApplicationError(error: unknown): string {
    if (error && typeof error === 'object' && 'translationKey' in error) {
      const payload = error as ApplicationErrorPayload
      const translated = t(payload.translationKey)
      return payload.details ? `${translated} (${payload.details})` : translated
    }

    if (error instanceof Error && error.message.startsWith('validation.')) {
      return t(error.message)
    }

    return t('errors.unexpected')
  }

  function notifySuccess(titleKey: string, descriptionKey?: string): void {
    toast.add({
      title: t(titleKey),
      description: descriptionKey ? t(descriptionKey) : undefined,
      color: 'success',
      icon: 'i-lucide-check-circle-2'
    })
  }

  function notifyUndoable(titleKey: string, onUndo: () => Promise<void> | void): void {
    toast.add({
      title: t(titleKey),
      color: 'success',
      icon: 'i-lucide-rotate-ccw',
      actions: [
        {
          label: t('common.actions.undo'),
          onClick: () => {
            void onUndo()
          }
        }
      ]
    })
  }

  function notifyError(error: unknown): void {
    toast.add({
      title: formatApplicationError(error),
      color: 'error',
      icon: 'i-lucide-alert-circle'
    })
  }

  return {
    formatApplicationError,
    notifySuccess,
    notifyUndoable,
    notifyError
  }
}
