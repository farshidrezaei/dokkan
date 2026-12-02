import { describe, expect, it } from 'vitest'
import {
  formatMaskedJalaliDateDisplay,
  formatMaskedPhoneDisplay,
  maskBarcodeValue,
  maskPinDigits,
  unmaskPhoneDigits
} from '~/utils/inputMasks'
import {
  convertJalaliSlugToIsoDate,
  formatIsoDateToJalaliSlug
} from '~/utils/jalaliDate'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { customerSchema } from '~/schemas/customer'

describe('inputMasks and Jalali conversions', () => {
  it('masks and unmasks Iranian mobile and landline phone numbers', () => {
    expect(unmaskPhoneDigits('۰۹۱۲-۳۴۵-۶۷۸۹')).toBe('09123456789')
    expect(formatMaskedPhoneDisplay('09123456789')).toBe('۰۹۱۲ ۳۴۵ ۶۷۸۹')
    expect(formatMaskedPhoneDisplay('02188776655')).toBe('۰۲۱ ۸۸۷۷ ۶۶۵۵')
  })

  it('masks PIN digits and barcode values safely', () => {
    expect(maskPinDigits('۱۲ab۳۴۵۶۷۸۹')).toBe('12345678')
    expect(maskBarcodeValue(' ۶۲۶ ۱۲۳\n')).toBe('626123')
  })

  it('formats masked Jalali dates and converts round-trip with ISO dates', () => {
    expect(formatMaskedJalaliDateDisplay('14050911')).toBe('۱۴۰۵/۰۹/۱۱')
    expect(convertJalaliSlugToIsoDate('۱۴۰۵/۰۹/۱۱')).toBe('2026-12-02')
    expect(convertJalaliSlugToIsoDate('1405/13/01')).toBeNull()
    expect(formatIsoDateToJalaliSlug('2026-12-02')).toBe('1405/09/11')
  })

  it('maps Zod validation issues to localized field errors via validateWithZodSchema', () => {
    const errors = validateWithZodSchema(
      customerSchema,
      { fullName: 'A', phoneNumber: '123' },
      (key) => `translated:${key}`
    )
    expect(errors.length).toBe(2)
    expect(errors[0]?.name).toBe('fullName')
    expect(errors[0]?.message).toBe('translated:validation.required')
    expect(errors[1]?.name).toBe('phoneNumber')
    expect(errors[1]?.message).toBe('translated:validation.invalidPhone')
  })
})
