/**
 * The editor's layout (2.1 §1): the left rail, the left panel, the canvas with the floating
 * toolbar and help button (toasts are Tessera's, in kit-editor's frame), and the right panel with its header; resizable panel edges
 * (`fitPanels`), keyboard regions (F6), and the UI requests the shell answers (panels, Dev Mode).
 */
import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent } from 'react'
import { useFrameComments, type KitCanvasView } from '@kition/base/editor'
import type { RefObject } from 'react'
import { MockupCanvas } from '../canvas/MockupCanvas'
import { useMockupKit } from '../kit/hooks'
import { regionKeyDown, regionProps } from '../kit/regions'
import { useUiRequest } from '../kit/requests'
import { LeftPanel } from '../left/LeftPanel'
import { LeftHost } from '../left/LeftHost'
import { DesignPanel } from '../design/DesignPanel'
import { PrototypePanel } from '../prototype/PrototypePanel'
import { DevPanel } from '../dev/DevPanel'
import { MenusHost } from '../menus/MenusHost'
import { DevHost } from '../dev/DevHost'
import { VersionHistory, useVersionHistoryOpen } from '../dev/VersionHistory'
import { PrototypeHost } from '../prototype/PrototypeHost'
import { TooltipLayer } from '../ui'
import { ScrollBar } from '../ui/ScrollBar'
import { HelpButton } from './HelpButton'
import { LeftRail } from './LeftRail'
import { PanelEdge } from './PanelEdge'
import { PresentButton, RightHeader } from './RightHeader'
import { Toolbar, ViewerTools } from './Toolbar'
import { panArrow } from './keys'
import { PANEL_DEFAULT, fitPanels } from './layout'

const WIDTHS_KEY = 'kit.mockup.panelWidths'

function storedWidths() {
  try {
    const value = JSON.parse(localStorage.getItem(WIDTHS_KEY) ?? 'null') as { left?: unknown; right?: unknown } | null
    const pick = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) ? v : PANEL_DEFAULT)
    return { left: pick(value?.left), right: pick(value?.right) }
  } catch {
    return { left: PANEL_DEFAULT, right: PANEL_DEFAULT }
  }
}

export function Shell({ onView }: { onView: (view: KitCanvasView) => void }) {
  const mockupKit = useMockupKit()
  const panelScroll = useRef<HTMLDivElement>(null)
  const { ui, t, readOnly } = mockupKit
  const root = useRef<HTMLDivElement>(null)
  const [width, setWidth] = useState(1440)
  const [asked, setAsked] = useState(storedWidths)
  const versions = useVersionHistoryOpen()

  useLayoutEffect(() => {
    const el = root.current
    if (!el) return undefined
    const observer = new ResizeObserver(() => setWidth(el.clientWidth))
    observer.observe(el)
    setWidth(el.clientWidth)
    return () => observer.disconnect()
  }, [])

  const widths = fitPanels(width, asked, ui.leftOpen)
  const ask = (next: { left: number; right: number }, done: boolean) => {
    const fitted = fitPanels(width, next, ui.leftOpen)
    const kept = { left: ui.leftOpen ? fitted.left : next.left, right: fitted.right }
    setAsked(kept)
    if (done) {
      try {
        localStorage.setItem(WIDTHS_KEY, JSON.stringify(kept))
      } catch {
        // No storage in this frame: the widths last for the session.
      }
    }
  }
  const resize = (side: 'left' | 'right') => (value: number, done: boolean) => ask({ ...asked, [side]: value }, done)
  // View ▸ Panels ▸ Reset panel widths (`view.panelWidths`): the widths it names, else both back to the default.
  useUiRequest('panel.widths', (data) => {
    const given = (data ?? {}) as { left?: unknown; right?: unknown }
    const pick = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) ? v : null)
    const left = pick(given.left)
    const right = pick(given.right)
    const neither = left === null && right === null
    ask({ left: left ?? (neither ? PANEL_DEFAULT : asked.left), right: right ?? (neither ? PANEL_DEFAULT : asked.right) }, true)
  })

  // The engine asks for panels (its View commands and shortcuts only request UI).
  useUiRequest('panel.devMode', () => ui.setRightTab(ui.rightTab === 'inspect' ? 'design' : 'inspect'))
  useUiRequest('panel.designPrototype', () => ui.setRightTab(ui.rightTab === 'design' ? 'prototype' : 'design'))
  useUiRequest('panel.design', () => ui.setRightTab('design'))
  useUiRequest('panel.prototype', () => ui.setRightTab('prototype'))
  useUiRequest('panel.leftSidebar', () => ui.setLeftOpen(!ui.leftOpen))
  useUiRequest('panel.layers', () => {
    ui.setLeftTab('file')
    ui.setLeftOpen(true)
  })
  useUiRequest('panel.assets', () => {
    ui.setLeftTab('assets')
    ui.setLeftOpen(true)
  })
  useUiRequest('palette.actions', () => ui.setActions(true))
  useUiRequest('canvas.pan', (data) => {
    const arrow = data as { key: string; shift: boolean }
    panArrow(mockupKit, arrow.key, arrow.shift)
  })

  // Escape and a press move the keyboard region; the region system handles F6.
  useEffect(() => {
    const el = root.current
    if (!el) return undefined
    const down = (event: PointerEvent) => {
      const region = event.target instanceof Element ? event.target.closest<HTMLElement>('[data-mockup-region]')?.dataset.mockupRegion : undefined
      el.dataset.region = region ?? 'canvas'
    }
    el.addEventListener('pointerdown', down, true)
    return () => el.removeEventListener('pointerdown', down, true)
  }, [])

  const keyDownCapture = (event: KeyboardEvent<HTMLDivElement>) => {
    if (regionKeyDown(root.current, event)) {
      event.preventDefault()
      event.stopPropagation()
    }
  }

  const hidden = ui.uiHidden
  const leftShown = ui.leftOpen && !hidden
  // The comments are the frame's panel, right of this one (KitCommon CM-C10).
  const body = ui.rightTab === 'prototype' ? <PrototypePanel /> : ui.rightTab === 'inspect' ? <DevPanel /> : <DesignPanel />
  return (
    <div
      ref={root}
      className="mockup-shell"
      data-viewer={readOnly || undefined}
      data-left={leftShown ? 'open' : 'closed'}
      data-ui={hidden ? 'hidden' : undefined}
      data-tab={ui.rightTab}
      style={{ ['--mockup-left' as string]: `${widths.left}px`, ['--mockup-right' as string]: readOnly ? '0px' : `${widths.right}px` }}
      onKeyDownCapture={keyDownCapture}
      data-testid="mockup-shell"
    >
      <nav className="mockup-rail" {...regionProps('layers', t('Sidebar'))} data-testid="mockup-rail">
        <LeftRail />
      </nav>
      <aside id="mockup-left-panel" className="mockup-left" {...regionProps('layers', t('Layers'))} aria-label={t(ui.leftTab === 'assets' ? 'Assets' : 'Layers')}>
        {leftShown ? versions && !readOnly ? <VersionHistory /> : <LeftPanel /> : null}
      </aside>
      <main className="mockup-canvas-cell" {...regionProps('canvas', t('region.canvas'))}>
        {readOnly && !hidden && (
          <div className="mockup-viewer-bar" {...regionProps('toolbar', t('region.toolbar'))}>
            <ViewerTools />
            <div className="mockup-viewer-present">
              <PresentButton />
            </div>
          </div>
        )}
        <MockupCanvas onView={onView} />
        {!hidden && !readOnly && <Toolbar />}
        {hidden ? null : <HelpButton />}
        {!readOnly && <DevHost />}
        <MenusHost />
        {!readOnly && <LeftHost />}
      </main>
      {!readOnly && <aside className="mockup-right" {...regionProps('properties', t(ui.rightTab === 'prototype' ? 'Prototype' : ui.rightTab === 'inspect' ? 'Dev Mode' : 'Design'))} data-testid="mockup-right">
        <RightHeader />
        <div ref={panelScroll} className="mockup-panel-scroll mockup-scroll-hidden">{body}</div>
        <ScrollBar target={panelScroll} testId="mockup-right-scrollbar" />
      </aside>}
      {leftShown ? <PanelEdge x={56 + widths.left} side="left" width={widths.left} onWidth={resize('left')} label={t('panel.resize')} testId="mockup-edge-left" /> : null}
      <CommentsShown root={root} />
      {hidden || readOnly ? null : <PanelEdge x={width - widths.right} side="right" width={widths.right} onWidth={resize('right')} label={t('panel.resize')} testId="mockup-edge-right" />}
      <PrototypeHost />
      <TooltipLayer />
    </div>
  )
}

/**
 * Marks the shell while the frame's comments panel shows (`data-comments`): the panel takes the
 * right panel's place (KitCommon CM-C10). Only this renders again when the frame's comments do.
 */
function CommentsShown({ root }: { root: RefObject<HTMLDivElement | null> }) {
  const shown = useFrameComments()?.shown === true
  useLayoutEffect(() => {
    const el = root.current
    if (!el) return
    if (shown) el.dataset.comments = 'open'
    else delete el.dataset.comments
  }, [root, shown])
  return null
}
