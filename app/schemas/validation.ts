import { z } from 'zod'
import { CurrencyUnit, PrintPaperProfile, ThemeMode } from '~/types/domain'
import { normalizeDigitsToEnglish } from '~/utils/persianNumbers'

export const MINIMUM_PIN_LENGTH = 4
export const MAXIMUM_PIN_LENGTH = 8
export const MINIMUM_SHOP_NAME_LENGTH = 2
export const MAXIMUM_SHOP_NAME_LENGTH = 120
export const MINIMUM_PHONE_LENGTH = 7
export const MAXIMUM_PHONE_LENGTH = 15
export const MINIMUM_STALE_DAYS = 1
export const MAXIMUM_STALE_DAYS = 365
export const MINIMUM_RETENTION_WEEKS = 1
export const MAXIMUM_RETENTION_WEEKS = 52
export const MINIMUM_AUTO_LOCK_MINUTES = 0
export const MAXIMUM_AUTO_LOCK_MINUTES = 240

const PIN_PATTERN = /^\d+$/
const PHONE_PATTERN = /^[0-9+\-\s]+$/
const HEX_COLOR_PATTERN = /^#[0-9a-fA-F]{6}$/

export const pinCodeSchema = z
  .string()
  .transform((rawValue) => normalizeDigitsToEnglish(rawValue.trim()))
  .refine(
    (normalized) =>
      normalized.length >= MINIMUM_PIN_LENGTH && normalized.length <= MAXIMUM_PIN_LENGTH,
    { message: 'validation.invalidPin' }
  )
  .refine((normalized) => PIN_PATTERN.test(normalized), {
    message: 'validation.invalidPin'
  })

export const phoneNumberSchema = z
  .string()
  .transform((rawValue) => normalizeDigitsToEnglish(rawValue.trim()))
  .refine(
    (normalized) =>
      normalized.length >= MINIMUM_PHONE_LENGTH && normalized.length <= MAXIMUM_PHONE_LENGTH,
    { message: 'validation.invalidPhone' }
  )
  .refine((normalized) => PHONE_PATTERN.test(normalized), {
    message: 'validation.invalidPhone'
  })

export const unlockApplicationSchema = z.object({
  pinCode: pinCodeSchema
})

export const initialSetupSchema = z
  .object({
    shopName: z
      .string()
      .trim()
      .min(MINIMUM_SHOP_NAME_LENGTH, { message: 'validation.required' })
      .max(MAXIMUM_SHOP_NAME_LENGTH, { message: 'validation.required' }),
    phoneNumber: phoneNumberSchema,
    address: z.string().trim().max(500, { message: 'errors.validationFailure' }),
    currencyUnit: z.nativeEnum(CurrencyUnit),
    hasRepairsModule: z.boolean(),
    printPaperProfile: z.nativeEnum(PrintPaperProfile),
    backupDirectoryPath: z.string().trim(),
    ownerPin: pinCodeSchema,
    confirmPin: pinCodeSchema
  })
  .refine((payload) => payload.ownerPin === payload.confirmPin, {
    path: ['confirmPin'],
    message: 'validation.pinMismatch'
  })

export const themeColorTokensSchema = z.object({
  background: z.string().regex(HEX_COLOR_PATTERN, { message: 'errors.validationFailure' }),
  surface: z.string().regex(HEX_COLOR_PATTERN, { message: 'errors.validationFailure' }),
  surfaceElevated: z.string().regex(HEX_COLOR_PATTERN, { message: 'errors.validationFailure' }),
  border: z.string().regex(HEX_COLOR_PATTERN, { message: 'errors.validationFailure' }),
  foreground: z.string().regex(HEX_COLOR_PATTERN, { message: 'errors.validationFailure' }),
  muted: z.string().regex(HEX_COLOR_PATTERN, { message: 'errors.validationFailure' }),
  primary: z.string().regex(HEX_COLOR_PATTERN, { message: 'errors.validationFailure' }),
  primaryForeground: z.string().regex(HEX_COLOR_PATTERN, { message: 'errors.validationFailure' }),
  accent: z.string().regex(HEX_COLOR_PATTERN, { message: 'errors.validationFailure' })
})

export const updateShopConfigurationSchema = z.object({
  shopName: z
    .string()
    .trim()
    .min(MINIMUM_SHOP_NAME_LENGTH, { message: 'validation.required' })
    .max(MAXIMUM_SHOP_NAME_LENGTH, { message: 'validation.required' }),
  phoneNumber: phoneNumberSchema,
  address: z.string().trim().max(500, { message: 'errors.validationFailure' }),
  currencyUnit: z.nativeEnum(CurrencyUnit),
  hasRepairsModule: z.boolean(),
  stalePriceThresholdDays: z.number().int().min(MINIMUM_STALE_DAYS).max(MAXIMUM_STALE_DAYS),
  printPaperProfile: z.nativeEnum(PrintPaperProfile),
  backupDirectoryPath: z.string().trim(),
  backupRetentionWeeks: z.number().int().min(MINIMUM_RETENTION_WEEKS).max(MAXIMUM_RETENTION_WEEKS),
  themeMode: z.nativeEnum(ThemeMode),
  customThemeTokens: themeColorTokensSchema.nullable().optional(),
  autoLockMinutes: z.number().int().min(MINIMUM_AUTO_LOCK_MINUTES).max(MAXIMUM_AUTO_LOCK_MINUTES)
})

export const changePinSchema = z
  .object({
    currentPin: pinCodeSchema,
    newPin: pinCodeSchema,
    confirmNewPin: pinCodeSchema
  })
  .refine((payload) => payload.newPin === payload.confirmNewPin, {
    path: ['confirmNewPin'],
    message: 'validation.pinMismatch'
  })

export type UnlockApplicationInput = z.infer<typeof unlockApplicationSchema>
export type InitialSetupInput = z.infer<typeof initialSetupSchema>
export type UpdateShopConfigurationSchemaInput = z.infer<typeof updateShopConfigurationSchema>
export type ChangePinSchemaInput = z.infer<typeof changePinSchema>
