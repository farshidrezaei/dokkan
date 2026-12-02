import fs from 'node:fs'
import path from 'node:path'

const ROOT_DIRECTORY = process.cwd()
const IGNORED_DIRECTORIES = new Set(['node_modules', 'target', '.nuxt', '.output', '.git', 'dist'])

const MAX_LINES_VUE_COMPONENT = 250
const MAX_LINES_TYPESCRIPT_MODULE = 220
const MAX_LINES_RUST_PRODUCTION = 300

function collectSourceFiles(directoryPath, results = []) {
  if (!fs.existsSync(directoryPath)) {
    return results
  }

  for (const entry of fs.readdirSync(directoryPath, { withFileTypes: true })) {
    if (IGNORED_DIRECTORIES.has(entry.name)) {
      continue
    }

    const fullPath = path.join(directoryPath, entry.name)
    if (entry.isDirectory()) {
      collectSourceFiles(fullPath, results)
    } else if (/\.(vue|ts|rs)$/.test(entry.name)) {
      results.push(fullPath)
    }
  }

  return results
}

function countRustProductionLines(content) {
  const lines = content.split('\n')
  const testModuleIndex = lines.findIndex(line => line.includes('#[cfg(test)]'))
  return testModuleIndex === -1 ? lines.length : testModuleIndex
}

function findProductionUnwraps(content) {
  const lines = content.split('\n')
  const hits = []

  for (let index = 0; index < lines.length; index++) {
    const line = lines[index]
    if (line.includes('#[cfg(test)]')) {
      break
    }
    if (/\.unwrap\(|\.expect\(/.test(line)) {
      hits.push(index + 1)
    }
  }

  return hits
}

function findExplicitAnyUsages(content) {
  const lines = content.split('\n')
  const hits = []

  for (let index = 0; index < lines.length; index++) {
    if (/:\s*any\b|<any>|as\s+any\b/.test(lines[index])) {
      hits.push(index + 1)
    }
  }

  return hits
}

const sourceFiles = [
  ...collectSourceFiles(path.join(ROOT_DIRECTORY, 'app')),
  ...collectSourceFiles(path.join(ROOT_DIRECTORY, 'src-tauri', 'src'))
]

const violations = []

for (const filePath of sourceFiles) {
  const relativePath = path.relative(ROOT_DIRECTORY, filePath)
  const content = fs.readFileSync(filePath, 'utf8')
  const totalLines = content.split('\n').length

  if (filePath.endsWith('.vue')) {
    if (totalLines > MAX_LINES_VUE_COMPONENT) {
      violations.push(`${relativePath}: ${totalLines} lines exceeds max ${MAX_LINES_VUE_COMPONENT} for .vue files`)
    }
    const anyLines = findExplicitAnyUsages(content)
    if (anyLines.length > 0) {
      violations.push(`${relativePath}: explicit 'any' found at line(s) ${anyLines.join(', ')}`)
    }
  } else if (filePath.endsWith('.ts')) {
    if (totalLines > MAX_LINES_TYPESCRIPT_MODULE) {
      violations.push(`${relativePath}: ${totalLines} lines exceeds max ${MAX_LINES_TYPESCRIPT_MODULE} for .ts files`)
    }
    const anyLines = findExplicitAnyUsages(content)
    if (anyLines.length > 0) {
      violations.push(`${relativePath}: explicit 'any' found at line(s) ${anyLines.join(', ')}`)
    }
  } else if (filePath.endsWith('.rs')) {
    const productionLines = countRustProductionLines(content)
    if (productionLines > MAX_LINES_RUST_PRODUCTION) {
      violations.push(`${relativePath}: ${productionLines} production lines exceeds max ${MAX_LINES_RUST_PRODUCTION} for .rs files`)
    }
    const unwrapLines = findProductionUnwraps(content)
    if (unwrapLines.length > 0) {
      violations.push(`${relativePath}: .unwrap()/.expect() in production code at line(s) ${unwrapLines.join(', ')}`)
    }
  }
}

if (violations.length > 0) {
  console.error('Architecture validation failed:')
  for (const violation of violations) {
    console.error(` - ${violation}`)
  }
  process.exit(1)
}

console.log(`Architecture validation passed across ${sourceFiles.length} source files.`)
