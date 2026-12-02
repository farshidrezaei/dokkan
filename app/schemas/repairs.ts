import { z } from 'zod'
import { PaymentMethod } from '~/types/domain'

export const repairTicketSchema = z.object({
  id: z.string().nullable().optional(),
  customerId: z.string().min(1, { message: 'validation.required' }),
  deviceName: z.string().trim().min(2, { message: 'validation.required' }).max(120),
  deviceSerial: z.string().trim().max(120).nullable().optional(),
  reportedIssue: z.string().trim().min(2, { message: 'validation.required' }).max(500),
  technicianNotes: z.string().trim().max(500).nullable().optional(),
  estimatedCost: z.number().int().min(0, { message: 'validation.nonNegativeNumber' }),
  laborFee: z.number().int().min(0, { message: 'validation.nonNegativeNumber' }),
  depositPaid: z.number().int().min(0, { message: 'validation.nonNegativeNumber' })
})

export const repairPartSchema = z.object({
  repairTicketId: z.string().min(1, { message: 'validation.required' }),
  productId: z.string().min(1, { message: 'validation.required' }),
  quantity: z.number().positive({ message: 'validation.positiveQuantity' })
})

export const repairSettlementSchema = z.object({
  ticketId: z.string().min(1, { message: 'validation.required' }),
  laborFee: z.number().int().min(0, { message: 'validation.nonNegativeNumber' }),
  settlementPaidAmount: z.number().int().min(0, { message: 'validation.nonNegativeNumber' }),
  paymentMethod: z.nativeEnum(PaymentMethod),
  technicianNotes: z.string().trim().max(500).nullable().optional()
})
