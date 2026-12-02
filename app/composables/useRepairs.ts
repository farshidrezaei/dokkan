import type {
  PagedResult,
  RepairPartInput,
  RepairSearchFilter,
  RepairSettlementInput,
  RepairStatus,
  RepairTicketInput,
  RepairTicketRecord
} from '~/types/domain'
import { invokeBackendCommand, isTauriRuntime } from '~/composables/useTauriCommands'

export function useRepairs() {
  const tickets = ref<RepairTicketRecord[]>([])
  const totalTicketsCount = ref(0)
  const isLoading = ref(false)

  async function refreshTickets(): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      tickets.value = await invokeBackendCommand<RepairTicketRecord[]>('list_repair_tickets')
      totalTicketsCount.value = tickets.value.length
    } finally {
      isLoading.value = false
    }
  }

  async function searchTickets(filter: RepairSearchFilter): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      const result = await invokeBackendCommand<PagedResult<RepairTicketRecord>>(
        'search_repair_tickets',
        { filter }
      )
      tickets.value = result.items
      totalTicketsCount.value = result.totalCount
    } finally {
      isLoading.value = false
    }
  }

  async function saveTicket(input: RepairTicketInput): Promise<RepairTicketRecord> {
    const saved = await invokeBackendCommand<RepairTicketRecord>('save_repair_ticket', { input })
    await refreshTickets()
    return saved
  }

  async function updateTicketStatus(
    ticketId: string,
    nextStatus: RepairStatus
  ): Promise<RepairTicketRecord> {
    const updated = await invokeBackendCommand<RepairTicketRecord>('update_repair_status', {
      ticketId,
      nextStatus
    })
    await refreshTickets()
    return updated
  }

  async function completeDelivery(input: RepairSettlementInput): Promise<RepairTicketRecord> {
    const updated = await invokeBackendCommand<RepairTicketRecord>('complete_repair_delivery', {
      input
    })
    await refreshTickets()
    return updated
  }

  async function attachPart(input: RepairPartInput): Promise<RepairTicketRecord> {
    const updated = await invokeBackendCommand<RepairTicketRecord>('attach_repair_part', { input })
    await refreshTickets()
    return updated
  }

  async function removePart(partId: string): Promise<RepairTicketRecord> {
    const updated = await invokeBackendCommand<RepairTicketRecord>('remove_repair_part', { partId })
    await refreshTickets()
    return updated
  }

  return {
    tickets,
    totalTicketsCount,
    isLoading,
    refreshTickets,
    searchTickets,
    saveTicket,
    updateTicketStatus,
    completeDelivery,
    attachPart,
    removePart
  }
}
