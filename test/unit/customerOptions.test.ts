import { describe, expect, it } from 'vitest'
import { buildCustomerSearchOptions } from '~/utils/customerOptions'
import type { CustomerRecord } from '~/types/domain'

describe('buildCustomerSearchOptions', () => {
  it('builds searchable customer options matching both ASCII and Persian mobile digits', () => {
    const customers: CustomerRecord[] = [
      {
        id: 'customer-1',
        fullName: 'محمدرضا کریمی',
        phoneNumber: '09123456789',
        secondaryPhone: null,
        notes: null,
        balance: 0,
        isArchived: false,
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z'
      }
    ]

    const options = buildCustomerSearchOptions(customers)
    expect(options).toHaveLength(1)
    expect(options[0]).toEqual({
      label: 'محمدرضا کریمی',
      description: '۰۹۱۲۳۴۵۶۷۸۹',
      searchPhone: '09123456789 ۰۹۱۲۳۴۵۶۷۸۹',
      value: 'customer-1'
    })
  })
})
