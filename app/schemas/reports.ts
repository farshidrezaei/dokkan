import { z } from 'zod'

export const expenseSchema = z.object({
  category: z.string().trim().min(1, { message: 'validation.required' }).max(80),
  title: z.string().trim().min(2, { message: 'validation.required' }).max(120),
  amount: z.number().int().positive({ message: 'validation.positiveQuantity' }),
  notes: z.string().trim().max(500).nullable().optional(),
  expenseDate: z.string().trim().min(10, { message: 'validation.required' }).max(32)
})

export const updateExpenseSchema = expenseSchema.extend({
  id: z.string().min(1, { message: 'validation.required' })
})
