import type { FormError } from '@nuxt/ui'
import type { z } from 'zod'

export function validateWithZodSchema<TSchema extends z.ZodTypeAny>(
  schema: TSchema,
  state: unknown,
  translate: (translationKey: string) => string
): FormError<string>[] {
  const parsed = schema.safeParse(state)
  if (parsed.success) {
    return []
  }

  return parsed.error.issues.map((issue) => ({
    name: issue.path.length > 0 ? issue.path.join('.') : undefined,
    message: translate(issue.message)
  }))
}
