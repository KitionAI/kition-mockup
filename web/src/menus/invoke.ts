/**
 * Running a menu, shortcut or palette item (upstream `menus::invoke`): items that need the editor
 * (dialogs, panels, the view, the clipboard) are handled here; the rest go to the engine through
 * the editor's `run`. The main menu, kit-editor's top bar, the Actions palette, the context menus
 * and the keys all come through here, so they behave the same.
 *
 * `interceptCommand` is also called by the editor's `run` (App.tsx) for an engine command asked
 * without values, so the top bar's items and kit-editor's shortcuts open the same dialogs.
 */
import { toast } from '@kition/tessera/ui'
import type { MockupKit } from '../kit/context'
import { dispatchUiRequests } from '../kit/requests'
import { openDialog } from '../dialogs/store'
import { openVersionHistory } from '../dev/store'
import { TOGGLES, VIEWER_COMMANDS, kitId } from './catalog'
import { openContextMenu } from './contextMenuStore'
import { own } from './strings'
import { documentAssets, keepPlacedImage } from '../kit/hostAssets'
import { SAVE_AS_DESIGN, saveImported } from './saveAsMockup'

let current: MockupKit | null = null

/** The editor's state for `interceptCommand` (set by `MenusHost` on every render). */
export function setMenusMockupKit(mockupKit: MockupKit) {
  current = mockupKit
}

const RECENTS_KEY = 'kit.mockup.recentActions'
/** Upstream `MAX_RECENT_ACTIONS`. */
export const MAX_RECENTS = 5

/** The palette's Recents (keys such as `command:edit.copy`), newest first. */
export function recentActions(): string[] {
  try {
    const value = JSON.parse(localStorage.getItem(RECENTS_KEY) ?? '[]') as unknown
    return Array.isArray(value) ? value.filter((key): key is string => typeof key === 'string').slice(0, MAX_RECENTS) : []
  } catch {
    return []
  }
}

/** Remembers an action run from the palette (upstream `record_recent`). */
export function recordRecent(key: string) {
  const list = [key, ...recentActions().filter((other) => other !== key)].slice(0, MAX_RECENTS)
  try {
    localStorage.setItem(RECENTS_KEY, JSON.stringify(list))
  } catch {
    // No storage in this frame: Recents last for the session only.
  }
}

/** Engine commands Dev Mode still runs (upstream `devinspect::dev_mode_allows`, for the edits the catalog marks). */
const DEV_MODE_OWN = ['annotation.', 'dev.', 'devMode.', 'devResource.', 'codeConnect.', 'comment.']

function devModeRefuses(mockupKit: MockupKit, id: string) {
  if (mockupKit.ui.rightTab !== 'inspect') return false
  const command = mockupKit.editor.byId.get(id)
  if (!command?.mutates || id === 'edit.undo' || id === 'edit.redo' || DEV_MODE_OWN.some((prefix) => id.startsWith(prefix))) return false
  return refusedInDevMode(mockupKit)
}

/** In Dev Mode an edit is refused with a note (a paste from the clipboard, a dropped file): answers whether it was. */
export function refusedInDevMode(mockupKit: MockupKit) {
  if (mockupKit.ui.rightTab !== 'inspect') return false
  toast.info(mockupKit.t('Dev Mode only inspects: switch to Design (Shift+D) to edit'))
  return true
}

/** Engine commands whose values a dialog asks for (upstream opens its dialog instead of running them). */
const DIALOG_COMMANDS: Record<string, (mockupKit: MockupKit) => void> = {
  'object.batchRename': (mockupKit) => {
    if (mockupKit.inspect.selection.length) openDialog('batchRename', { ids: mockupKit.inspect.selection })
  },
  'text.link': () => openDialog('link'),
  'vector.offset': () => openDialog('offset'),
  'object.moveToPage': () => openDialog('moveToPage'),
  // File ▸ Save to version history (⌥⌘S): the version panel's save form, as upstream.
  'file.saveVersion': () => openVersionHistory(true),
  'file.import': (mockupKit) => void importFile(mockupKit, false),
  'file.placeImage': (mockupKit) => void importFile(mockupKit, true),
  // Values kept in Preferences: the palette and menus open it rather than reset them.
  'prefs.nudge': () => openDialog('preferences'),
}

/**
 * For the editor's `run`: handles engine command `id` asked without values when the editor shows
 * a dialog for it (or Dev Mode refuses it). Answers whether it was handled.
 */
export function interceptCommand(id: string, params: Record<string, unknown> | undefined): boolean {
  const mockupKit = current
  if (!mockupKit || (params && Object.keys(params).length)) return false
  // The editor's own commands (Copy as, the panels, zoom…), asked for by id from any menu.
  if (isKitCommand(id) && !mockupKit.editor.byId.has(id)) {
    runKit(mockupKit, id)
    return true
  }
  if (devModeRefuses(mockupKit, id)) return true
  const open = DIALOG_COMMANDS[id]
  if (!open) return false
  open(mockupKit)
  return true
}

/** Runs a menu row's command: a `kit:` row in the editor, an engine row through the editor's `run`. */
export function runMenuCommand(mockupKit: MockupKit, command: string) {
  const own = kitId(command)
  if (own) runKit(mockupKit, own)
  // A toggle changes no document: the panels and check marks ask again.
  else
    void mockupKit.editor.run(command).then(() => {
      if (TOGGLES.has(command)) void mockupKit.refresh()
    })
}

/** Whether `id` is one the editor runs itself (upstream ids the engine's catalog leaves out). */
export function isKitCommand(id: string) {
  return id in KIT_ACTIONS
}

const ask = (kind: string, data: Record<string, unknown> = {}) => dispatchUiRequests([{ kind, data }])

/**
 * Save as Kition mockup (G5): the imported `.fig` or `.sketch` design as a `.kmockup` beside it
 * (the engine's `nativeFile`), which the host then opens in this tab.
 */
async function saveImportedAsMockup(mockupKit: MockupKit) {
  const { host } = mockupKit.editor
  const { path } = host.init.document
  const notices = { unavailable: own(mockupKit, 'asset.notKept'), missing: own(mockupKit, 'asset.missing') }
  try {
    const written = await saveImported({
      path,
      // Of the editor's newest state: the design may be read anew, or another opened, meanwhile.
      design: () => (host.init.document.path === path ? (current ?? mockupKit).doc : null),
      changed: own(mockupKit, 'file.changedMeanwhile'),
      keepImages: (doc, images) => documentAssets(host, doc).keepAll(images, notices),
      write: (path, bytes) => host.exportFile(path, bytes),
      open: (path) => host.peer.request('host/open', { link: { path }, placement: 'tab' }),
    })
    toast.success(own(mockupKit, 'file.savedAsMockup', { name: written.slice(written.lastIndexOf('/') + 1) }))
  } catch (error) {
    toast.error(error instanceof Error ? error.message : String(error))
  }
}

const KIT_ACTIONS: Record<string, (mockupKit: MockupKit) => void> = {
  [SAVE_AS_DESIGN]: (mockupKit) => void saveImportedAsMockup(mockupKit),
  'edit.copyAsText': (mockupKit) => void copyAsText(mockupKit),
  'edit.copyAsCss': (mockupKit) => void copyAsCss(mockupKit),
  'edit.copyAsSvg': (mockupKit) => void copyAsSvg(mockupKit),
  'edit.copyAsPng': (mockupKit) => void copyAsPng(mockupKit),
  'edit.copyLink': (mockupKit) => {
    const id = mockupKit.inspect.selection[0]
    if (id === undefined) return
    void writeText(`kition-mockup://node/${id}`).then((ok) => ok && toast.info(mockupKit.t('Link copied')))
  },
  // View > Show/Hide UI: the panels, the toolbar and the help button go, the canvas stays.
  'view.toggleUi': (mockupKit) => mockupKit.ui.toggleUi(),
  'view.panelWidths': () => ask('panel.widths'),
  'view.layers': () => ask('panel.layers'),
  'view.assets': () => ask('panel.assets'),
  'view.design': () => ask('panel.design'),
  'view.prototype': () => ask('panel.prototype'),
  'view.designPrototype': () => ask('panel.designPrototype'),
  'view.leftSidebar': () => ask('panel.leftSidebar'),
  'view.zoomIn': (mockupKit) => void mockupKit.viewTo('view.zoomIn'),
  'view.zoomOut': (mockupKit) => void mockupKit.viewTo('view.zoomOut'),
  'view.zoom100': (mockupKit) => void mockupKit.viewTo('view.zoom100'),
  'view.zoom50': (mockupKit) => void mockupKit.viewTo('view.zoom50'),
  'view.zoom200': (mockupKit) => void mockupKit.viewTo('view.zoom200'),
  'view.zoomFit': (mockupKit) => void mockupKit.viewTo('view.zoomFit'),
  'view.zoomSelection': (mockupKit) => void mockupKit.viewTo('view.zoomSelection'),
  'view.contextMenu': (mockupKit) => openContextMenuAtSelection(mockupKit),
  'app.preferences': () => openDialog('preferences'),
  'app.actions': (mockupKit) => mockupKit.ui.setActions(!mockupKit.ui.actions),
  'libraries.open': () => ask('panel.libraries'),
  // Upstream opens the libraries view with its publish form: the kit's view always shows it.
  'libraries.publish': () => ask('panel.libraries', { publish: true }),
  // The frame's list of shortcuts (MenusHost).
  'help.shortcuts': () => ask('panel.shortcuts'),
  'proto.present': () => ask('present'),
}

/** Runs one of the editor's own commands (`view.zoomIn`, `help.shortcuts`, …). */
export function runKit(mockupKit: MockupKit, id: string) {
  if (!mockupKit.readOnly || VIEWER_COMMANDS.has(id)) KIT_ACTIONS[id]?.(mockupKit)
}

/** Runs `id` as the palette and keys do: the editor's own command, or the engine's through `run` (dialogs included). */
export function invoke(mockupKit: MockupKit, id: string) {
  if (isKitCommand(id)) runKit(mockupKit, id)
  else void mockupKit.editor.run(id)
}

/** Shift+F10 (upstream `view.contextMenu`): the canvas context menu at the selection's centre, else the canvas's. */
export function openContextMenuAtSelection(mockupKit: MockupKit) {
  const surface = document.querySelector('[data-testid="kit-canvas-surface"]')?.getBoundingClientRect()
  const view = mockupKit.canvas.current?.view()
  const bounds = mockupKit.inspect.selectionArea
  let x = surface ? surface.left + surface.width / 2 : window.innerWidth / 2
  let y = surface ? surface.top + surface.height / 2 : window.innerHeight / 2
  if (surface && view && bounds) {
    x = surface.left + (bounds.x + bounds.width / 2 - view.x) * view.zoom
    y = surface.top + (bounds.y + bounds.height / 2 - view.y) * view.zoom
  }
  openContextMenu({ clientX: x, clientY: y, source: 'canvas' })
}

// ---------------------------------------------------------------------------------------------
// Clipboard and files

async function writeText(text: string) {
  try {
    await navigator.clipboard.writeText(text)
    return true
  } catch {
    // A frame without clipboard access: the fallback copy through a hidden field.
    const field = document.createElement('textarea')
    field.value = text
    field.style.position = 'fixed'
    field.style.opacity = '0'
    document.body.appendChild(field)
    field.select()
    const ok = document.execCommand('copy')
    field.remove()
    return ok
  }
}

export function fromBase64(data: string): Uint8Array {
  const text = atob(data)
  const bytes = new Uint8Array(text.length)
  for (let index = 0; index < text.length; index += 1) bytes[index] = text.charCodeAt(index)
  return bytes
}

export function toBase64(bytes: Uint8Array) {
  let text = ''
  for (let index = 0; index < bytes.length; index += 0x8000) text += String.fromCharCode(...bytes.subarray(index, index + 0x8000))
  return btoa(text)
}

type NodeJson = { id: number; name?: string; type?: string; characters?: string }

async function copyAsText(mockupKit: MockupKit) {
  const nodes = await Promise.all(mockupKit.inspect.selection.map((id) => mockupKit.query<NodeJson>('node', { id }).catch(() => null)))
  const text = nodes.filter((node): node is NodeJson => typeof node?.characters === 'string').map((node) => node.characters as string)
  if (await writeText(text.join('\n'))) toast.info(mockupKit.t('Copied as text'))
}

async function copyAsCss(mockupKit: MockupKit) {
  const id = mockupKit.inspect.selection[0]
  if (id === undefined) return
  const answer = await mockupKit.run<{ code?: string }>('inspect.code', { id, language: 'css' })
  if (typeof answer?.code === 'string' && (await writeText(answer.code))) toast.info(mockupKit.t('Copied as CSS'))
}

async function copyAsSvg(mockupKit: MockupKit) {
  const ids = mockupKit.inspect.selection
  if (!ids.length) return
  const answer = await mockupKit.run<{ data?: string }>('file.export', { ids, format: 'svg' })
  if (typeof answer?.data !== 'string') return
  if (await writeText(new TextDecoder().decode(fromBase64(answer.data)))) toast.info(mockupKit.t('Copied as SVG'))
}

async function copyAsPng(mockupKit: MockupKit) {
  const ids = mockupKit.inspect.selection
  if (!ids.length) return
  const answer = await mockupKit.run<{ data?: string }>('file.export', { ids, format: 'png', scale: 1 })
  if (typeof answer?.data !== 'string') return
  try {
    const blob = new Blob([fromBase64(answer.data) as BlobPart], { type: 'image/png' })
    await navigator.clipboard.write([new ClipboardItem({ 'image/png': blob })])
    toast.info(mockupKit.t('Copied as PNG'))
  } catch (error) {
    toast.error(error instanceof Error ? error.message : String(error))
  }
}

/** A file name from a layer or file name: no slashes or characters file systems refuse. */
export function fileName(name: string, extension: string) {
  const base = name.replace(/[\\/:*?"<>|]+/g, '-').trim() || 'Untitled'
  return `${base}.${extension}`
}

const IMPORT_TYPES = ['kmockup', 'fig', 'json', 'svg', 'sketch', 'png', 'jpg', 'jpeg', 'gif', 'webp']
const IMAGE_TYPES = ['mp4', 'mov', 'webm', 'png', 'jpg', 'jpeg', 'gif', 'webp', 'svg']

/**
 * A file the person picks through the host (its picker, then `host/read`): its name and bytes, or
 * null when they picked none or the host can't pick (a toast says so). The editor has no file
 * field of its own: files go only through the host.
 */
export async function pickFile(mockupKit: MockupKit, purpose: string, accept: string[]): Promise<{ name: string; bytes: Uint8Array } | null> {
  const { host } = mockupKit.editor
  if (!host.init.capabilities.includes('pick-file')) {
    toast.info(own(mockupKit, 'import.noPicker'))
    return null
  }
  try {
    const path = await host.pick(purpose, accept)
    if (!path) return null
    const { bytes } = await host.files.read(path)
    return { name: path.split('/').pop() ?? path, bytes: new Uint8Array(bytes) }
  } catch (error) {
    toast.error(error instanceof Error ? error.message : String(error))
    return null
  }
}

/** File > Import from file… and Place image…: the host's picker, then `file.import` / `file.placeImage` with the bytes. */
async function importFile(mockupKit: MockupKit, image: boolean) {
  const picked = await pickFile(mockupKit, image ? 'image' : 'import', image ? IMAGE_TYPES : IMPORT_TYPES)
  if (!picked) return
  const { name } = picked
  if (image && !(await keepPlacedImage(mockupKit, picked.bytes, name))) return
  try {
    const data = toBase64(picked.bytes)
    const view = mockupKit.canvas.current?.view()
    // The view's centre, in page coordinates (document pixels plus the area's origin).
    const area = mockupKit.inspect.area
    const at = view ? { x: area.x + view.x + view.width / view.zoom / 2, y: area.y + view.y + view.height / view.zoom / 2 } : {}
    const answer = await mockupKit.run<{ warnings?: unknown[]; summary?: Record<string, unknown> }>(image ? 'file.placeImage' : 'file.import', { data, name, ...at })
    if (!answer) return
    if (!image && (answer.summary || answer.warnings?.length)) openDialog('importReport', { name, summary: answer.summary ?? null, warnings: answer.warnings ?? [], how: 'pages' })
  } catch (error) {
    toast.error(error instanceof Error ? error.message : String(error))
  }
}
