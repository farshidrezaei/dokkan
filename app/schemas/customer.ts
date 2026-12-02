import { z } from 'zod'
import { phoneNumberSchema } from '~/schemas/validation'

export const customerSchema = z.object({
  id: z.string().nullable().optional(),
  fullName: z
    .string()
    .trim()
    .min(2, { message: 'validation.required' })
    .max(120, { message: 'validation.required' }),
  phoneNumber: phoneNumberSchema,
  secondaryPhone: z
    .string()
    .trim()
    .refine((value) => value.length === 0 || phoneNumberSchema.safeParse(value).success, {
      message: 'validation.invalidPhone'
    })
    .nullable()
    .optional(),
  notes: z.string().trim().max(500).nullable().optional()
})

export const customerLedgerAdjustmentSchema = z.object({
  customerId: z.string().min(1, { message: 'validation.required' }),
  entryKind: z.enum(['payment', 'charge']),
  amount: z.number().int().positive({ message: 'validation.positiveQuantity' }),
  notes: z.string().trim().max(500).nullable().optional()
})
