import { z } from 'zod'
import { PriceRoundingStrategy } from '~/types/domain'

export const MINIMUM_PRICE_PERCENTAGE_CHANGE = -90
export const MAXIMUM_PRICE_PERCENTAGE_CHANGE = 500
const MAXIMUM_NAME_LENGTH = 120

export const categorySchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, { message: 'validation.required' })
    .max(MAXIMUM_NAME_LENGTH, { message: 'validation.required' })
})

export const renameCategorySchema = z.object({
  categoryId: z.string().min(1, { message: 'validation.required' }),
  name: z
    .string()
    .trim()
    .min(1, { message: 'validation.required' })
    .max(MAXIMUM_NAME_LENGTH, { message: 'validation.required' })
})

export const productSchema = z.object({
  id: z.string().nullable().optional(),
  categoryId: z.string().nullable().optional(),
  sku: z.string().trim().max(80).nullable().optional(),
  barcode: z.string().trim().max(100).nullable().optional(),
  name: z
    .string()
    .trim()
    .min(1, { message: 'validation.required' })
    .max(MAXIMUM_NAME_LENGTH, { message: 'validation.required' }),
  unit: z
    .string()
    .trim()
    .min(1, { message: 'validation.required' })
    .max(40, { message: 'validation.required' }),
  purchasePrice: z.number().int().min(0, { message: 'validation.nonNegativeNumber' }),
  sellingPrice: z.number().int().min(0, { message: 'validation.nonNegativeNumber' }),
  stockQuantity: z.number().min(0, { message: 'validation.nonNegativeNumber' }),
  minimumStockAlert: z.number().min(0, { message: 'validation.nonNegativeNumber' }),
  customAttributes: z.record(z.string().trim().min(1), z.string())
})

export const bulkPricePercentageSchema = z
  .number()
  .min(MINIMUM_PRICE_PERCENTAGE_CHANGE, { message: 'validation.invalidPercentage' })
  .max(MAXIMUM_PRICE_PERCENTAGE_CHANGE, { message: 'validation.invalidPercentage' })

export const bulkPriceUpdateSchema = z.object({
  categoryId: z.string().nullable().optional(),
  percentageChange: bulkPricePercentageSchema,
  roundingStrategy: z.nativeEnum(PriceRoundingStrategy),
  shouldOnlyUpdateStale: z.boolean()
})

export const purchaseInvoiceItemSchema = z.object({
  productId: z.string().min(1, { message: 'validation.required' }),
  quantity: z.number().positive({ message: 'validation.positiveQuantity' }),
  unitPurchasePrice: z.number().int().min(0, { message: 'validation.nonNegativeNumber' })
})

export const purchaseInvoiceSchema = z.object({
  supplierName: z
    .string()
    .trim()
    .min(2, { message: 'validation.required' })
    .max(MAXIMUM_NAME_LENGTH, { message: 'validation.required' }),
  items: z.array(purchaseInvoiceItemSchema).min(1, { message: 'validation.emptyCart' }),
  notes: z.string().trim().max(500).nullable().optional()
})
