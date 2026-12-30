/**
 * What this person's editor keeps between designs, in every design and in none: the panels' sizes,
 * and what they used last. Kition Base's kit storage holds it, under this kit's id; without storage
 * (a sandboxed frame) each lasts as long as the page.
 */
import { readKitStore, removeKitStore, writeKitStore } from '@kition/base/editor'

const KIT = 'kit.mockup'

const size = (raw: unknown) => (typeof raw === 'number' && Number.isFinite(raw) ? raw : undefined)
const texts = (raw: unknown) => (Array.isArray(raw) ? raw.filter((each): each is string => typeof each === 'string') : undefined)

export type PanelWidths = { left: number; right: number }

/** The panels' widths as they were dragged last; `initial` for one that was not. */
export function panelWidths(initial: number): PanelWidths {
  const kept = readKitStore(KIT, 'panelWidths', (raw) => (raw && typeof raw === 'object' ? (raw as { left?: unknown; right?: unknown }) : undefined))
  return { left: size(kept?.left) ?? initial, right: size(kept?.right) ?? initial }
}

export function keepPanelWidths(widths: PanelWidths) {
  writeKitStore(KIT, 'panelWidths', widths)
}

/** The pages list's height as its splitter was dragged last, null when it follows the panel. */
export function pagesHeight(): number | null {
  return readKitStore(KIT, 'pagesHeight', size) ?? null
}

export function keepPagesHeight(height: number | null) {
  if (height === null) removeKitStore(KIT, 'pagesHeight')
  else writeKitStore(KIT, 'pagesHeight', height)
}

/** Upstream `MAX_RECENT_ACTIONS`. */
const MOST_ACTIONS = 5
const MOST_FAMILIES = 8

/** The palette's Recents (keys such as `command:edit.copy`), newest first. */
export function recentActions(): string[] {
  return (readKitStore(KIT, 'recentActions', texts) ?? []).slice(0, MOST_ACTIONS)
}

/** Remembers an action run from the palette (upstream `record_recent`). */
export function recordRecent(key: string) {
  writeKitStore(KIT, 'recentActions', [key, ...recentActions().filter((other) => other !== key)].slice(0, MOST_ACTIONS))
}

/** The font families used last, newest first. */
export function recentFamilies(): string[] {
  return (readKitStore(KIT, 'recentFonts', texts) ?? []).slice(0, MOST_FAMILIES)
}

export function rememberFamily(family: string) {
  const others = recentFamilies().filter((other) => other.toLowerCase() !== family.toLowerCase())
  writeKitStore(KIT, 'recentFonts', [family, ...others].slice(0, MOST_FAMILIES))
}
