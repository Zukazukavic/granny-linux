/**
 * Minimal parser for Valve's KeyValues format (used by `libraryfolders.vdf`
 * and `appmanifest_*.acf`).
 */

export type VdfValue = string | VdfObject

export interface VdfObject {
  [key: string]: VdfValue
}

interface Token {
  type: 'string' | 'open' | 'close' | 'eof'
  value: string
}

function tokenize(input: string): Token[] {
  const tokens: Token[] = []
  let index = 0

  while (index < input.length) {
    const char = input[index]

    if (char === '"') {
      let value = ''
      index++
      while (index < input.length) {
        const current = input[index]
        if (current === '\\' && index + 1 < input.length) {
          const next = input[index + 1]
          if (next === 'n') value += '\n'
          else if (next === 't') value += '\t'
          else value += next
          index += 2
          continue
        }
        if (current === '"') {
          index++
          break
        }
        value += current
        index++
      }
      tokens.push({ type: 'string', value })
      continue
    }

    if (char === '{') {
      tokens.push({ type: 'open', value: '{' })
      index++
      continue
    }

    if (char === '}') {
      tokens.push({ type: 'close', value: '}' })
      index++
      continue
    }

    if (char === '/' && input[index + 1] === '/') {
      while (index < input.length && input[index] !== '\n') index++
      continue
    }

    if (/\s/.test(char)) {
      index++
      continue
    }

    // Unquoted token. Conditional expressions such as [$WIN32] are ignored.
    let value = ''
    while (index < input.length && !/[\s{}"]/.test(input[index])) {
      value += input[index]
      index++
    }
    if (value.startsWith('[')) continue
    if (value) tokens.push({ type: 'string', value })
  }

  tokens.push({ type: 'eof', value: '' })
  return tokens
}

function parseObject(tokens: Token[], position: { index: number }): VdfObject {
  const result: VdfObject = {}

  while (position.index < tokens.length) {
    const token = tokens[position.index]
    if (token.type === 'eof' || token.type === 'close') {
      position.index++
      break
    }
    if (token.type !== 'string') {
      position.index++
      continue
    }

    const key = token.value
    position.index++

    const next = tokens[position.index]
    if (!next) break

    if (next.type === 'open') {
      position.index++
      result[key] = parseObject(tokens, position)
      continue
    }

    if (next.type === 'string') {
      result[key] = next.value
      position.index++
      continue
    }

    // Key without a value.
    result[key] = ''
    position.index++
  }

  return result
}

/** Parses a KeyValues document and returns the root object. */
export function parseVdf(input: string): VdfObject {
  const tokens = tokenize(input)
  const position = { index: 0 }

  // The first token is the root key, e.g. "libraryfolders".
  const rootKey = tokens[position.index]?.type === 'string' ? tokens[position.index].value : ''
  if (rootKey) position.index++
  if (tokens[position.index]?.type === 'open') position.index++

  const contents = parseObject(tokens, position)
  return rootKey ? { [rootKey]: contents } : contents
}

/** Reads a string value from a nested KeyValues object. */
export function vdfString(source: VdfObject, ...path: string[]): string {
  let current: VdfValue | undefined = source
  for (const key of path) {
    if (!current || typeof current !== 'object') return ''
    current = current[key]
  }
  return typeof current === 'string' ? current : ''
}
