import type { CustomerRecord } from '~/types/domain'
import { formatPersianDigits } from '~/utils/persianNumbers'

export interface CustomerSearchOption {
  label: string
  description: string
  searchPhone: string
  value: string
}

export function buildCustomerSearchOptions(customers: CustomerRecord[]): CustomerSearchOption[] {
  return customers.map((customer) => {
    const persianPhone = formatPersianDigits(customer.phoneNumber)
    return {
      label: customer.fullName,
      description: persianPhone,
      searchPhone: `${customer.phoneNumber} ${persianPhone}`,
      value: customer.id
    }
  })
}
