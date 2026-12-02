import { describe, expect, it } from 'vitest'
import { buildUtf8CsvContent } from '../../app/utils/csvExport'

describe('csvExport', () => {
  it('prepends UTF-8 BOM and escapes commas and quotes properly', () => {
    const csv = buildUtf8CsvContent(
      ['نام کالا', 'قیمت'],
      [
        ['سیم, ۲.۵', 120000],
        ['کلید "مینیاتوری"', 85000]
      ]
    )

    expect(csv.startsWith('\uFEFF')).toBe(true)
    expect(csv).toContain('"سیم, ۲.۵",120000')
    expect(csv).toContain('"کلید ""مینیاتوری""",85000')
  })
})
