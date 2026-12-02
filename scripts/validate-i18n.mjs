import fs from 'node:fs'
import path from 'node:path'

const ROOT_DIRECTORY = process.cwd()
const LOCALE_FILE_PATH = path.join(ROOT_DIRECTORY, 'i18n', 'locales', 'fa.json')
const SOURCE_DIRECTORIES = [path.join(ROOT_DIRECTORY, 'app')]
const SCAN_EXTENSIONS = new Set(['.vue', '.ts'])
const PERSIAN_CHARACTER_PATTERN = /[\u0600-\u06FF]/
const TRANSLATION_CALL_PATTERN = /(?:\$t|(?<![a-zA-Z0-9_])t)\(\s*['"]([a-zA-Z0-9_.-]+)['"]/g

const ALLOWED_PERSIAN_LITERAL_PATHS = new Set([
  path.normalize('app/utils/persianNumbers.ts'),
  path.normalize('app/utils/jalaliDate.ts')
])

function flattenLocaleObject(node, prefix = '', result = new Map()) {
  if (typeof node === 'string') {
    result.set(prefix, node)
    return result
  }

  if (node !== null && typeof node === 'object' && !Array.isArray(node)) {
    for (const [key, value] of Object.entries(node)) {
      const nextPrefix = prefix ? `${prefix}.${key}` : key
      flattenLocaleObject(value, nextPrefix, result)
    }
  }

  return result
}

function collectSourceFiles(directory, collected = []) {
  if (!fs.existsSync(directory)) {
    return collected
  }

  for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
    const fullPath = path.join(directory, entry.name)
    if (entry.isDirectory()) {
      collectSourceFiles(fullPath, collected)
    } else if (entry.isFile() && SCAN_EXTENSIONS.has(path.extname(entry.name))) {
      collected.push(fullPath)
    }
  }

  return collected
}

function stripComments(source, extension) {
  let cleaned = source.replace(/\/\*[\s\S]*?\*\//g, '')
  cleaned = cleaned.replace(/^\s*\/\/.*$/gm, '')
  if (extension === '.vue') {
    cleaned = cleaned.replace(/<!--[\s\S]*?-->/g, '')
  }
  return cleaned
}

function main() {
  if (!fs.existsSync(LOCALE_FILE_PATH)) {
    console.error(`Missing locale dictionary: ${LOCALE_FILE_PATH}`)
    process.exit(1)
  }

  const rawLocaleContent = fs.readFileSync(LOCALE_FILE_PATH, 'utf8')
  const parsedLocale = JSON.parse(rawLocaleContent)
  const flattenedKeys = flattenLocaleObject(parsedLocale)

  const emptyKeys = []
  for (const [key, value] of flattenedKeys.entries()) {
    if (value.trim().length === 0) {
      emptyKeys.push(key)
    }
  }

  const missingKeys = []
  const hardcodedPersianLines = []

  const files = SOURCE_DIRECTORIES.flatMap((directory) => collectSourceFiles(directory))
  for (const filePath of files) {
    const relativePath = path.normalize(path.relative(ROOT_DIRECTORY, filePath))
    const rawContent = fs.readFileSync(filePath, 'utf8')
    const cleanedContent = stripComments(rawContent, path.extname(filePath))

    let match
    TRANSLATION_CALL_PATTERN.lastIndex = 0
    while ((match = TRANSLATION_CALL_PATTERN.exec(cleanedContent)) !== null) {
      const translationKey = match[1]
      if (!flattenedKeys.has(translationKey)) {
        missingKeys.push(`${relativePath}: ${translationKey}`)
      }
    }

    if (!ALLOWED_PERSIAN_LITERAL_PATHS.has(relativePath)) {
      const lines = cleanedContent.split(/\r?\n/)
      lines.forEach((line, index) => {
        if (PERSIAN_CHARACTER_PATTERN.test(line)) {
          hardcodedPersianLines.push(`${relativePath}:${index + 1}: ${line.trim()}`)
        }
      })
    }
  }

  if (emptyKeys.length > 0 || missingKeys.length > 0 || hardcodedPersianLines.length > 0) {
    if (emptyKeys.length > 0) {
      console.error('Empty translation values in fa.json:', emptyKeys)
    }
    if (missingKeys.length > 0) {
      console.error('Missing translation keys in fa.json:', missingKeys)
    }
    if (hardcodedPersianLines.length > 0) {
      console.error('Hardcoded Persian strings detected (violates Zero Hardcoded Strings Contract):')
      for (const line of hardcodedPersianLines) {
        console.error(`  ${line}`)
      }
    }
    process.exit(1)
  }

  console.log(`i18n validation passed: ${flattenedKeys.size} keys verified across ${files.length} source files.`)
}

main()
