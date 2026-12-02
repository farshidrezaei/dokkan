import type { CustomerHistory, RepairTicketRecord, SaleRecord } from '~/types/domain'
import { printActiveWebview } from '~/composables/useTauriCommands'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'

export type PrintablePayload =
  | { kind: 'sale'; sale: SaleRecord }
  | { kind: 'repair'; ticket: RepairTicketRecord }
  | { kind: 'customerStatement'; history: CustomerHistory }

export function usePrintableDocument() {
  const activeDocument = useState<PrintablePayload | null>('dokkan-printable-document', () => null)
  const isPreviewModalOpen = useState<boolean>('dokkan-printable-preview-open', () => false)
  const isPrinting = useState<boolean>('dokkan-printable-printing', () => false)
  const { notifyError } = useApplicationNotifications()

  function openPreview(payload: PrintablePayload): void {
    activeDocument.value = payload
    isPreviewModalOpen.value = true
  }

  async function executePrint(): Promise<void> {
    if (!activeDocument.value || !import.meta.client) {
      return
    }
    isPrinting.value = true
    try {
      await nextTick()
      await new Promise<void>((resolve) => {
        requestAnimationFrame(() => requestAnimationFrame(() => resolve()))
      })
      await printActiveWebview()
    } catch (error) {
      notifyError(error)
    } finally {
      isPrinting.value = false
    }
  }

  function printSaleInvoice(sale: SaleRecord): Promise<void> {
    openPreview({ kind: 'sale', sale })
    return Promise.resolve()
  }

  function printRepairSlip(ticket: RepairTicketRecord): Promise<void> {
    openPreview({ kind: 'repair', ticket })
    return Promise.resolve()
  }

  function printCustomerStatement(history: CustomerHistory): Promise<void> {
    openPreview({ kind: 'customerStatement', history })
    return Promise.resolve()
  }

  return {
    activeDocument,
    isPreviewModalOpen,
    isPrinting,
    executePrint,
    printSaleInvoice,
    printRepairSlip,
    printCustomerStatement
  }
}
