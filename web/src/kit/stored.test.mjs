// What the editor keeps between designs is in Kition Base's kit storage, under this kit's id.
import test, { beforeEach } from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync, readdirSync } from 'node:fs'
import { keepPagesHeight, keepPanelWidths, pagesHeight, panelWidths, recentActions, recentFamilies, recordRecent, rememberFamily } from './stored.ts'

const kept = new Map()
const storage = {
  getItem: (key) => kept.get(key) ?? null,
  setItem: (key, value) => void kept.set(key, String(value)),
  removeItem: (key) => void kept.delete(key),
}
beforeEach(() => {
  kept.clear()
  globalThis.window = { localStorage: storage }
})

test('the panels and the pages list keep the size they were dragged to', () => {
  assert.deepEqual(panelWidths(240), { left: 240, right: 240 })
  assert.equal(pagesHeight(), null)
  keepPanelWidths({ left: 300, right: 280 })
  keepPagesHeight(160)
  assert.deepEqual(panelWidths(240), { left: 300, right: 280 })
  assert.equal(pagesHeight(), 160)
  assert.deepEqual([...kept.keys()].sort(), ['kit:kit.mockup:pagesHeight', 'kit:kit.mockup:panelWidths'])
  keepPagesHeight(null)
  assert.equal(pagesHeight(), null)
})

test('the actions and the font families used last come first, once, up to a few', () => {
  for (const key of ['a', 'b', 'c', 'd', 'e', 'f', 'b']) recordRecent(key)
  assert.deepEqual(recentActions(), ['b', 'f', 'e', 'd', 'c'])
  for (const family of ['Inter', 'Lora', 'inter']) rememberFamily(family)
  assert.deepEqual(recentFamilies(), ['inter', 'Lora'])
  assert.deepEqual([...kept.keys()].sort(), ['kit:kit.mockup:recentActions', 'kit:kit.mockup:recentFonts'])
})

test('a value of another shape, or no storage at all, reads as nothing kept', () => {
  kept.set('kit:kit.mockup:panelWidths', '{"left":"wide","right":260}')
  kept.set('kit:kit.mockup:pagesHeight', '"tall"')
  kept.set('kit:kit.mockup:recentActions', '{')
  kept.set('kit:kit.mockup:recentFonts', '["Inter",3]')
  assert.deepEqual([panelWidths(240), pagesHeight(), recentActions(), recentFamilies()], [{ left: 240, right: 260 }, null, [], ['Inter']])
  globalThis.window = {
    get localStorage() {
      throw new Error('denied')
    },
  }
  recordRecent('a')
  keepPagesHeight(160)
  assert.deepEqual([panelWidths(240), pagesHeight(), recentActions(), recentFamilies()], [{ left: 240, right: 240 }, null, [], []])
})

test('the editor keeps nothing in the browser by another way', () => {
  const source = new URL('../', import.meta.url)
  const files = readdirSync(source, { recursive: true }).filter((file) => /\.tsx?$/.test(file))
  assert.ok(files.length > 50, `${files.length} files`)
  assert.deepEqual(files.filter((file) => /\b(local|session)Storage\b/.test(readFileSync(new URL(file, source), 'utf8'))), [])
})
