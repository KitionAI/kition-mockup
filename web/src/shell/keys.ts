/**
 * The shell's own keys (2.7 §3), for upstream commands the kit's engine leaves to the editor (the
 * view, the panels): zoom steps and fits, Shift+E Design and Prototype, Alt+1/2 and Alt+8/9 panels,
 * Shift+I Resources, Cmd+K Actions, the number keys for opacity, the arrows that pan with
 * nothing selected, Escape showing the UI View ▸ Show/Hide UI hid, and vector edit mode's tool letters and Cmd+A. The frame gives every other key to the tools and the engine's command
 * shortcuts.
 */
import type { KeyboardEvent } from 'react'
import { isMac } from '@kition/base/editor'
import type { MockupKit } from '../kit/context'
import { composingKey } from '../canvas/inputMethod'
import { regionKeyDown } from '../kit/regions'

/** Two digits typed this close together are one exact opacity (4 then 5: 45 %). */
const DIGITS_MS = 600
/** How far an arrow pans the view with nothing selected (Shift: five times), in screen pixels. */
const PAN_PX = 64
const PAN_BIG_PX = 320

let digits: { typed: string; at: number } | null = null

/**
 * The number keys (upstream: the preference Use number keys for opacity, on by default): 1…9 set
 * the selection's opacity to 10 %…90 %, 0 to 100 %, and a second digit within 0.6 s makes the
 * two an exact percentage (`object.opacityKeys`). Not while editing text or vector points.
 */
function opacityKey(mockupKit: MockupKit, event: KeyboardEvent) {
  const digit = /^Digit([0-9])$/.exec(event.code)?.[1] ?? /^Numpad([0-9])$/.exec(event.code)?.[1]
  if (digit === undefined || event.shiftKey || event.altKey || event.metaKey || event.ctrlKey) return false
  const { inspect } = mockupKit
  if (!inspect.selection.length || mockupKit.tools.wantsText || inspect.editing === 'text' || inspect.vectorEdit || mockupKit.ui.rightTab === 'inspect') return false
  const now = performance.now()
  const typed = digits && digits.typed.length === 1 && now - digits.at <= DIGITS_MS ? digits.typed + digit : digit
  digits = { typed, at: now }
  // Preferences ▸ Use number keys for opacity can turn them off (the digit then does nothing).
  void mockupKit
    .query<{ numberKeysOpacity?: boolean }>('prefs')
    .then((prefs) => (prefs.numberKeysOpacity === false ? null : mockupKit.run('object.opacityKeys', { digits: typed })))
    .catch(() => undefined)
  return true
}

/** The arrows with nothing selected pan the view (the same screen distance at any zoom). */
function panKey(mockupKit: MockupKit, event: KeyboardEvent) {
  if (event.altKey || event.metaKey || event.ctrlKey) return false
  const { inspect } = mockupKit
  if (inspect.selection.length || mockupKit.tools.wantsText || inspect.editing === 'text' || inspect.vectorEdit) return false
  return panArrow(mockupKit, event.key, event.shiftKey)
}

/** A direct arrow or one the tool returned after the pointer was released. */
export function panArrow(mockupKit: MockupKit, key: string, shift: boolean) {
  const step = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[key]
  if (!step) return false
  const handle = mockupKit.canvas.current
  const view = handle?.view()
  if (!handle || !view || !(view.zoom > 0)) return false
  const px = shift ? PAN_BIG_PX : PAN_PX
  handle.panTo(view.x + (step[0] * px) / view.zoom, view.y + (step[1] * px) / view.zoom)
  return true
}

/**
 * Vector edit mode's own keys, before the tools' letters and the command shortcuts: V, P,
 * B (or Shift+B), Q, X, Shift+E and Shift+W pick the edit tools (P must not choose the Pen tool,
 * which would leave edit mode), and Cmd+A selects every point (not the layers). The rest of its
 * keys reach the engine already: Enter, Escape, Delete and the arrows through the tools, Cmd+J and
 * Shift+Cmd+J through their commands. Each runs a command, in order after the canvas's events.
 */
function vectorEditKey(mockupKit: MockupKit, event: KeyboardEvent) {
  if (!mockupKit.inspect.vectorEdit || mockupKit.tools.wantsText || event.altKey) return false
  const mod = isMac() ? event.metaKey : event.ctrlKey
  const other = isMac() ? event.ctrlKey : event.metaKey
  if (other) return false
  const letter = /^Key([A-Z])$/.exec(event.code)?.[1]
  if (!letter) return false
  if (mod) {
    if (letter !== 'A' || event.shiftKey) return false
    void mockupKit.run('vector.edit.selectAll', {})
    return true
  }
  const tool = (event.shiftKey ? VECTOR_SHIFT_KEYS : VECTOR_KEYS)[letter]
  if (!tool) return false
  void mockupKit.run('vector.edit.tool', { tool })
  return true
}

/** The edit tools' letters (the engine's `vectoredit::key`), and those taken with Shift. */
const VECTOR_KEYS: Record<string, string> = { V: 'move', P: 'pen', B: 'paint', Q: 'lasso', X: 'cut' }
const VECTOR_SHIFT_KEYS: Record<string, string> = { B: 'paint', E: 'eraser', W: 'width' }

export function shellKeyDown(mockupKit: MockupKit, event: KeyboardEvent): boolean {
  // A key of an input method's composition is the input method's.
  if (composingKey(event.nativeEvent)) return false
  const mod = isMac() ? event.metaKey : event.ctrlKey
  const { ui } = mockupKit
  const code = event.code
  // F6 and Shift+F6 with the keyboard on the editor's root (after a click on the canvas or Enter in
  // a field): the shell's own region handler sees only keys from inside the shell.
  if (event.key === 'F6' && regionKeyDown(document.querySelector<HTMLElement>('.mockup-shell'), event)) return true
  if (!mockupKit.readOnly && (vectorEditKey(mockupKit, event) || opacityKey(mockupKit, event))) return true
  if (panKey(mockupKit, event)) return true
  // View ▸ Show/Hide UI hid the panels: Escape with nothing selected shows them again.
  if (ui.uiHidden && event.key === 'Escape' && !event.shiftKey && !event.altKey && !event.metaKey && !event.ctrlKey && !mockupKit.inspect.selection.length && !mockupKit.tools.wantsText && mockupKit.inspect.editing === 'none') {
    ui.toggleUi()
    return true
  }
  if (mod && !event.altKey && (code === 'Equal' || code === 'Minus' || code === 'NumpadAdd' || code === 'NumpadSubtract')) {
    void mockupKit.viewTo(code === 'Minus' || code === 'NumpadSubtract' ? 'view.zoomOut' : 'view.zoomIn')
    return true
  }
  if (mod && !event.altKey && !event.shiftKey && code === 'Digit0') {
    void mockupKit.viewTo('view.zoom100')
    return true
  }
  if (mod && !event.altKey && !event.shiftKey && code === 'KeyK') {
    if (!mockupKit.readOnly) ui.setActions(!ui.actions)
    return true
  }
  if (mod) return false
  if (mockupKit.readOnly && !event.shiftKey && !event.altKey && (code === 'KeyH' || code === 'KeyV')) {
    mockupKit.tools.select(code === 'KeyH' ? 'hand' : 'move')
    return true
  }
  if (!event.shiftKey && !event.altKey && code === 'KeyN' && !mockupKit.tools.wantsText && !mockupKit.inspect.vectorEdit) {
    void mockupKit.viewTo('view.nextFrame')
    return true
  }
  if (event.shiftKey && !event.altKey) {
    switch (code) {
      case 'Digit0':
        void mockupKit.viewTo('view.zoom100')
        return true
      case 'Digit1':
        void mockupKit.viewTo('view.zoomFit')
        return true
      case 'Digit2':
        void mockupKit.viewTo('view.zoomSelection')
        return true
      case 'KeyN':
        if (mockupKit.tools.wantsText) return false
        void mockupKit.viewTo('view.prevFrame')
        return true
      case 'KeyE':
        if (mockupKit.readOnly) return true
        if (mockupKit.tools.wantsText || mockupKit.inspect.vectorEdit) return false
        ui.setRightTab(ui.rightTab === 'design' ? 'prototype' : 'design')
        return true
      case 'KeyI':
        if (mockupKit.readOnly) return true
        if (mockupKit.tools.wantsText) return false
        ui.setLeftTab('assets')
        ui.setLeftOpen(true)
        return true
    }
  }
  if (event.altKey && !event.shiftKey) {
    switch (code) {
      case 'Digit1':
        ui.setLeftTab('file')
        ui.setLeftOpen(true)
        return true
      case 'Digit2':
        if (mockupKit.readOnly) return true
        ui.setLeftTab('assets')
        ui.setLeftOpen(true)
        return true
      case 'Digit8':
        ui.setRightTab('design')
        return true
      case 'Digit9':
        if (mockupKit.readOnly) return true
        ui.setRightTab('prototype')
        return true
    }
  }
  return false
}
