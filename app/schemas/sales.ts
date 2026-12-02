import { z } from 'zod'
import { PaymentMethod } from '~/types/domain'

export const saleItemSchema = z.object({
  productId: z.string().min(1, { message: 'validation.required' }),
  quantity: z.number().positive({ message: 'validation.positiveQuantity' }),
  unitSellingPrice: z.number().int().min(0, { message: 'validation.nonNegativeNumber' })
})

export const createSaleSchema = z
  .object({
    customerId: z.string().nullable().optional(),
    items: z.array(saleItemSchema).min(1, { message: 'validation.emptyCart' }),
    discountAmount: z.number().int().min(0, { message: 'validation.nonNegativeNumber' }),
    paidAmount: z.number().int().min(0, { message: 'validation.nonNegativeNumber' }),
    paymentMethod: z.nativeEnum(PaymentMethod),
    cashPaidAmount: z.number().int().min(0).nullable().optional(),
    cardPaidAmount: z.number().int().min(0).nullable().optional(),
    notes: z.string().trim().max(500).nullable().optional()
  })
  .superRefine((payload, context) => {
    const subtotal = payload.items.reduce(
      (sum, item) => sum + Math.round(item.quantity * item.unitSellingPrice),
      0
    )
    if (payload.discountAmount > subtotal) {
      context.addIssue({
        code: z.ZodIssueCode.custom,
        path: ['discountAmount'],
        message: 'validation.discountExceedsTotal'
      })
      return
    }
    const total = subtotal - payload.discountAmount
    const needsCustomer =
      payload.paymentMethod === PaymentMethod.CreditLedger || payload.paidAmount < total
    if (needsCustomer && (!payload.customerId || payload.customerId.trim().length === 0)) {
      context.addIssue({
        code: z.ZodIssueCode.custom,
        path: ['customerId'],
        message: 'validation.customerRequiredForCredit'
      })
    }
  })

export const saleReturnItemSchema = z.object({
  saleItemId: z.string().min(1, { message: 'validation.required' }),
  quantity: z.number().positive({ message: 'validation.positiveQuantity' })
})

export const saleReturnSchema = z.object({
  saleId: z.string().min(1, { message: 'validation.required' }),
  items: z.array(saleReturnItemSchema).min(1, { message: 'validation.emptyCart' }),
  notes: z.string().trim().max(500).nullable().optional()
})
