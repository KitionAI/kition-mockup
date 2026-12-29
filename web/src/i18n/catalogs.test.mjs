// What every catalog must say as the English does, whatever its language.
import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync, readdirSync } from 'node:fs'

const FOLDER = new URL('.', import.meta.url)
/** A catalog's one-line entries: the English text, and this language's. */
const entries = (name) => [...readFileSync(new URL(name, FOLDER), 'utf8').matchAll(/^"((?:[^"\\]|\\.)*)"\s*=\s*"((?:[^"\\]|\\.)*)"$/gm)].map(([, text, said]) => ({ text, said }))
/** The file extensions a text names (`.kmockup`, `.fig`). */
const extensions = (text) => new Set(text.match(/(?<![\w.…])\.[a-z][a-z0-9]+\b/g) ?? [])

test('a translation names the file extensions the text names', () => {
  const wrong = []
  let seen = 0
  for (const name of readdirSync(FOLDER).filter((file) => file.endsWith('.toml'))) {
    for (const { text, said } of entries(name)) {
      const named = extensions(text)
      seen += named.size
      if ([...named].some((extension) => !said.includes(extension))) wrong.push(`${name}: ${said}`)
    }
  }
  assert.ok(seen > 100, `${seen} extensions found`)
  assert.deepEqual(wrong, [])
})
