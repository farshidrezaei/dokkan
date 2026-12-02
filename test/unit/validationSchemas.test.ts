import { describe, expect, it } from 'vitest'
import {
  initialSetupSchema,
  unlockApplicationSchema,
  updateShopConfigurationSchema
} from '~/schemas/validation'
import { bulkPricePercentageSchema, productSchema, renameCategorySchema } from '~/schemas/inventory'
import { customerSchema } from '~/schemas/customer'
import { createSaleSchema } from '~/schemas/sales'
import { repairSettlementSchema, repairTicketSchema } from '~/schemas/repairs'
import { expenseSchema } from '~/schemas/reports'
import {
  CurrencyUnit,
  PaymentMethod,
  PrintPaperProfile,
  ThemeMode
} from '~/types/domain'

describe('Zod dual-layer frontend schemas', () => {
  it('validates unlock PIN with Persian digit normalization', () => {
    const valid = unlockApplicationSchema.safeParse({ pinCode: '۱۲۳۴' })
    expect(valid.success).toBe(true)
    if (valid.success) {
      expect(valid.data.pinCode).toBe('1234')
    }

    const tooShort = unlockApplicationSchema.safeParse({ pinCode: '123' })
    expect(tooShort.success).toBe(false)
    if (!tooShort.success) {
      expect(tooShort.error.issues[0]?.message).toBe('validation.invalidPin')
    }
  })

  it('enforces matching owner PIN in initial setup schema', () => {
    const mismatch = initialSetupSchema.safeParse({
      shopName: 'Test Shop',
      phoneNumber: '۰۹۱۲۳۴۵۶۷۸۹',
      address: 'Tehran',
      currencyUnit: CurrencyUnit.Toman,
      hasRepairsModule: true,
      printPaperProfile: PrintPaperProfile.Thermal80mm,
      backupDirectoryPath: '',
      ownerPin: '1234',
      confirmPin: '5678'
    })

    expect(mismatch.success).toBe(false)
    if (!mismatch.success) {
      expect(mismatch.error.issues.some((issue) => issue.message === 'validation.pinMismatch')).toBe(
        true
      )
    }
  })

  it('validates bulk anti-inflation percentage boundaries', () => {
    expect(bulkPricePercentageSchema.safeParse(15).success).toBe(true)
    expect(bulkPricePercentageSchema.safeParse(-95).success).toBe(false)
    expect(bulkPricePercentageSchema.safeParse(600).success).toBe(false)
  })

  it('validates product, customer, sale, repair, expense, and theme schemas', () => {
    expect(
      productSchema.safeParse({
        name: 'Switch',
        unit: 'piece',
        purchasePrice: 10000,
        sellingPrice: 15000,
        stockQuantity: 10,
        minimumStockAlert: 2,
        customAttributes: { voltage: '220V' }
      }).success
    ).toBe(true)

    expect(
      customerSchema.safeParse({
        fullName: 'Ali Rezaei',
        phoneNumber: '۰۹۱۲۱۱۱۲۲۳۳'
      }).success
    ).toBe(true)

    const creditWithoutCustomer = createSaleSchema.safeParse({
      customerId: null,
      items: [{ productId: 'p1', quantity: 1, unitSellingPrice: 10000 }],
      discountAmount: 0,
      paidAmount: 0,
      paymentMethod: PaymentMethod.CreditLedger
    })
    expect(creditWithoutCustomer.success).toBe(false)

    expect(
      repairTicketSchema.safeParse({
        customerId: 'c1',
        deviceName: 'Drill',
        reportedIssue: 'Motor noise',
        estimatedCost: 100000,
        laborFee: 50000,
        depositPaid: 20000
      }).success
    ).toBe(true)

    expect(
      expenseSchema.safeParse({
        category: 'utilities',
        title: 'Electricity Bill',
        amount: 250000,
        expenseDate: '2026-12-02'
      }).success
    ).toBe(true)

    expect(
      updateShopConfigurationSchema.safeParse({
        shopName: 'Alavi Shop',
        phoneNumber: '09123456789',
        address: 'Tehran',
        currencyUnit: CurrencyUnit.Toman,
        hasRepairsModule: true,
        stalePriceThresholdDays: 30,
        printPaperProfile: PrintPaperProfile.Thermal80mm,
        backupDirectoryPath: '/backups',
        backupRetentionWeeks: 8,
        themeMode: ThemeMode.Light,
        customThemeTokens: null,
        autoLockMinutes: 15
      }).success
    ).toBe(true)

    expect(
      updateShopConfigurationSchema.safeParse({
        shopName: 'Alavi Shop',
        phoneNumber: '09123456789',
        address: 'Tehran',
        currencyUnit: CurrencyUnit.Toman,
        hasRepairsModule: true,
        stalePriceThresholdDays: 30,
        printPaperProfile: PrintPaperProfile.Thermal80mm,
        backupDirectoryPath: '/backups',
        backupRetentionWeeks: 8,
        themeMode: ThemeMode.Light,
        customThemeTokens: null,
        autoLockMinutes: 999
      }).success
    ).toBe(false)

    expect(
      repairSettlementSchema.safeParse({
        ticketId: 'r1',
        laborFee: 120000,
        settlementPaidAmount: 100000,
        paymentMethod: PaymentMethod.Cash,
        technicianNotes: 'Cleaned motor'
      }).success
    ).toBe(true)

    expect(
      renameCategorySchema.safeParse({
        categoryId: 'cat1',
        name: 'Lighting'
      }).success
    ).toBe(true)
  })
})
