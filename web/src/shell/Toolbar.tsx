/**
 * The floating bottom toolbar (2.1 §4): six tool groups with their flyouts,
 * Resources and Actions, and the mode switcher (Draw, Design, Prototype, Inspect); or, instead of
 * it, the view-only, vector edit and shape builder pills.
 */
import { useLayoutEffect, useMemo, useRef, useState, type RefObject } from 'react'
import { isMac } from '@kition/base/editor'
import { BlocksIcon, BrushIcon, ChevronDownIcon, CodeXmlIcon, PaletteIcon, ShapeBuilderIcon, ShapeBuilderMinusIcon, WorkflowIcon, ZapIcon, type IconComponent } from '@kition/tessera/icons/react'
import { Button, IconButton, ContextMenu, Segmented, toast } from '@kition/tessera/ui'
import { tipped } from '../ui/controls'
import { useMockupKit, useQuery, useTools } from '../kit/hooks'
import { regionProps } from '../kit/regions'
import { focusEditor, menuReturn } from '../kit/focus'
import type { RightTab } from '../kit/types'
import { menuRows } from '../ui/menuRows'
import { prettyShortcut, tip } from '../ui/shortcuts'
import { ActionsPalette } from '../menus/ActionsPalette'
import { NOTICE_GAP, NOTICE_OFFSET } from './layout'
import { ALL_TOOLS, TOOL_GROUPS, VECTOR_TOOLS, type ToolDef, type ToolGroup } from './tools'

export function Toolbar() {
  const { inspect, t } = useMockupKit()
  const activeTool = useTools((tools) => tools.active)
  const pill = useRef<HTMLDivElement>(null)
  const shown = inspect.vectorEdit ? 'vector' : activeTool === 'shapeBuilder' ? 'builder' : 'main'
  usePillLayout(pill, shown)
  let content
  if (inspect.vectorEdit) content = <VectorEditPill tool={inspect.vectorEdit.tool} />
  else if (shown === 'builder') content = <ShapeBuilderPill />
  else content = <MainPill pill={pill} />
  const main = shown === 'main'
  return (
    <div className="mockup-pill-row">
      <div ref={pill} className="mockup-pill" data-main={main || undefined} style={main ? undefined : { paddingRight: 4 }} {...regionProps('toolbar', t('region.toolbar'))} data-testid="mockup-toolbar" onPointerDown={(event) => event.stopPropagation()}>
        {content}
      </div>
    </div>
  )
}

/**
 * What the pill's place on the screen decides, read again when it or something in it changes its
 * size: a divider at the edge of a row that wrapped is not drawn (`data-edge`), and notices show
 * above the pill, however tall it is.
 */
function usePillLayout(pill: RefObject<HTMLDivElement | null>, shown: string) {
  useLayoutEffect(() => {
    const el = pill.current
    if (!el) return undefined
    const middle = (item: Element) => {
      const box = item.getBoundingClientRect()
      return box.top + box.height / 2
    }
    const read = () => {
      for (const divider of el.querySelectorAll('.mockup-pill-divider')) {
        const row = middle(divider)
        const between = [divider.previousElementSibling, divider.nextElementSibling].every((item) => item !== null && Math.abs(middle(item) - row) < 4)
        divider.toggleAttribute('data-edge', !between)
      }
      const offset = Math.max(NOTICE_OFFSET, Math.round(window.innerHeight - el.getBoundingClientRect().top) + NOTICE_GAP)
      if (toast.configuration().offset !== offset) toast.configure({ offset })
    }
    const observer = new ResizeObserver(read)
    observer.observe(el)
    for (const item of el.children) observer.observe(item)
    read()
    return () => {
      observer.disconnect()
      toast.configure({ offset: NOTICE_OFFSET })
    }
  }, [pill, shown])
}

function useToolInfo() {
  const list = useTools((tools) => tools.tools)
  // The engine's own labels and shortcuts win over the static table (they follow its keymap).
  return useMemo(() => {
    const byId = new Map(list.map((tool) => [tool.id, tool]))
    return (def: ToolDef): ToolDef => {
      const engine = byId.get(def.id)
      return engine ? { ...def, label: engine.label || def.label, shortcut: engine.shortcut ?? def.shortcut } : def
    }
  }, [list])
}

function MainPill({ pill }: { pill: RefObject<HTMLDivElement | null> }) {
  const { tools, ui, t } = useMockupKit()
  const info = useToolInfo()
  const [last, setLast] = useState<Record<string, string>>({})
  const [flyout, setFlyout] = useState<string | null>(null)
  const buttons = useRef<Record<string, HTMLButtonElement | null>>({})
  const active = useTools((current) => current.active)

  const choose = (id: string) => {
    if (ui.rightTab === 'inspect' && !['move', 'hand', 'comment'].includes(id)) ui.setRightTab('design')
    tools.select(id)
  }

  const shownTool = (group: ToolGroup) => group.tools.find((tool) => tool.id === active) ?? group.tools.find((tool) => tool.id === last[group.key]) ?? group.tools[0]

  const openGroup = flyout ? TOOL_GROUPS.find((group) => group.key === flyout) : null
  const anchor = openGroup ? buttons.current[openGroup.key] : null
  const pillRect = pill.current?.getBoundingClientRect()
  const anchorRect = anchor && pillRect ? { left: anchor.getBoundingClientRect().left, top: pillRect.top, right: anchor.getBoundingClientRect().left + 220, bottom: pillRect.top } : null

  const mode = ui.rightTab === 'prototype' ? 2 : ui.rightTab === 'inspect' ? 3 : active === 'pencil' ? 0 : 1
  const setMode = (next: number) => {
    const tab: RightTab = next === 2 ? 'prototype' : next === 3 ? 'inspect' : 'design'
    if (next === 0) {
      ui.setRightTab('design')
      tools.select('pencil')
      return
    }
    if (next === 1 && active === 'pencil') tools.select('move')
    // Leaving Design ends the Pen tool (`end_pen_outside_design`).
    if (tab !== 'design' && active === 'pen') tools.select('move')
    ui.setRightTab(tab)
  }
  // The modes' icons differ from the tools' (Draw is not the Pencil tool, Design not the Frame tool).
  const modes: Array<{ label: string; icon: IconComponent }> = [
    { label: 'Draw', icon: BrushIcon },
    { label: 'Design', icon: PaletteIcon },
    { label: 'Prototype', icon: WorkflowIcon },
    { label: 'Inspect', icon: CodeXmlIcon },
  ]

  return (
    <>
      {TOOL_GROUPS.map((group) => {
        const tool = info(shownTool(group))
        const pressed = group.tools.some((item) => item.id === active)
        return (
          <span key={group.key} style={{ display: 'flex', alignItems: 'center' }}>
            <IconButton
              size="sm"
              icon={tool.icon}
              label={t(tool.label)}
              iconSize={18}
              ref={(el) => void (buttons.current[group.key] = el)}
              className="mockup-tool"
              pressed={pressed}
              data-tip={tip(t(tool.label), tool.shortcut)}
              data-mockup-prefer={pressed || undefined}
              data-testid={`mockup-tool-${group.key}`}
              data-tool={tool.id}
              onClick={() => choose(tool.id)}
              tooltip="none"
            />
            {group.tools.length > 1 ? (
              <IconButton
                icon={ChevronDownIcon}
                iconSize={14}
                label={t(group.flyout)}
                tooltip="none"
                className="mockup-caret"
                aria-haspopup="menu"
                aria-expanded={flyout === group.key}
                data-testid={`mockup-caret-${group.key}`}
                onClick={() => setFlyout((now) => (now === group.key ? null : group.key))}
              />
            ) : null}
          </span>
        )
      })}
      {/* Resources and Actions wrap together. */}
      <span style={{ display: 'flex', alignItems: 'center' }}>
        <IconButton
          size="sm"
          icon={BlocksIcon}
          label={t('Resources')}
          iconSize={18}
          className="mockup-tool"
          data-tip={tip(t('Resources'), 'Shift+I')}
          data-testid="mockup-resources"
          onClick={() => {
          ui.setLeftTab('assets')
          ui.setLeftOpen(true)
        }}
          tooltip="none"
        />
        <IconButton size="sm" icon={ZapIcon} label={t('Actions')} iconSize={18} className="mockup-tool" pressed={ui.actions} data-tip={tip(t('Actions'), 'Cmd+K')} data-testid="mockup-actions" onClick={() => ui.setActions(!ui.actions)} tooltip="none" />
      </span>
      <span className="mockup-pill-divider" />
      <Segmented
        size="md"
        cellWidth={34}
        tooltip="none"
        className="mockup-modes"
        label={t('Mode')}
        value={String(mode)}
        segments={tipped(modes.map((item, index) => ({ value: String(index), label: t(item.label), icon: item.icon, testId: `mockup-mode-${item.label.toLowerCase()}` })))}
        onChange={(index) => setMode(Number(index))}
      />
      {openGroup && anchorRect ? (
        <ContextMenu
          anchor={anchorRect}
          side="above"
          flip={false}
          offset={8}
          minWidth={220}
          label={t(openGroup.flyout)}
          testId={`mockup-flyout-${openGroup.key}`}
          portal
          returnFocus={menuReturn}
          onClose={() => setFlyout(null)}
        >
          {menuRows(openGroup.tools.map((def) => {
            const tool = info(def)
            return {
              label: t(tool.label),
              icon: tool.icon,
              checked: tool.id === active,
              shortcut: prettyShortcut(tool.shortcut),
              testId: `mockup-flyout-tool-${tool.id}`,
              onSelect: () => {
                setLast((now) => ({ ...now, [openGroup.key]: tool.id }))
                choose(tool.id)
              },
            }
          }))}
        </ContextMenu>
      ) : null}
      {ui.actions ? <ActionsPalette anchor={pill.current} onClose={() => ui.setActions(false)} /> : null}
    </>
  )
}

export function ViewerTools() {
  const { tools, t, ui } = useMockupKit()
  const active = useTools((current) => current.active)
  const info = useToolInfo()
  const shown = ['move', 'hand'].map((id) => {
    const tool = info(ALL_TOOLS.find((item) => item.id === id)!)
    return id === 'move' ? { ...tool, label: 'Select layer' } : tool
  })
  return (
    <>
      {shown.map((tool) => (
        <IconButton size="sm" icon={tool.icon} label={t(tool.label)} iconSize={18} key={tool.id} className="mockup-tool" pressed={active === tool.id} data-tip={tip(t(tool.label), tool.shortcut)} onClick={() => tools.select(tool.id)} data-testid={`mockup-tool-${tool.id}`} tooltip="none" />
      ))}
      <Button size="2xs" variant="ghost" pressed={ui.rightTab === 'inspect'} onClick={() => ui.setRightTab(ui.rightTab === 'inspect' ? 'design' : 'inspect')} data-testid="mockup-viewer-measure">{t('Measurements')}</Button>
    </>
  )
}

function VectorEditPill({ tool }: { tool: string }) {
  const { run, t } = useMockupKit()
  const answer = useQuery<{ tools?: Array<{ id: string; label: string; shortcut: string | null }> }>('vectorEdit')
  const shown = VECTOR_TOOLS.map((def) => {
    const engine = answer?.tools?.find((item) => item.id === def.id)
    return engine ? { ...def, label: engine.label, shortcut: engine.shortcut } : def
  })
  // A click with the mouse leaves the keys with the canvas (Enter would press the button again);
  // a button pressed from the keyboard (F6 to the toolbar) keeps the focus.
  const pick = (clicks: number, tool: string) => {
    void run('vector.edit.tool', { tool })
    if (clicks > 0) focusEditor()
  }
  return (
    <>
      {shown.map((def) => (
        <IconButton size="sm" icon={def.icon} label={t(def.label)} iconSize={18} key={def.id} className="mockup-tool" pressed={tool === def.id} data-tip={def.id === 'bend' ? `${t('Bend')}  hold ${isMac() ? '⌘' : 'Ctrl'}` : tip(t(def.label), def.shortcut)} onClick={(event) => pick(event.detail, def.id)} data-testid={`mockup-vector-tool-${def.id}`} tooltip="none" />
      ))}
      <span className="mockup-pill-divider" style={{ marginRight: 9 }} />
      <Button variant="primary" size="xs" className="mockup-done" data-tip={tip(t('Done editing'), 'Escape')} onClick={() => void run('vector.edit.end', {})} data-testid="mockup-vector-done">
        {t('Done')}
      </Button>
    </>
  )
}

function ShapeBuilderPill() {
  const { run, t, tools } = useMockupKit()
  const [remove, setRemove] = useState(false)
  // Upstream asks for overlapping shapes until the selection makes regions.
  const regions = useQuery<{ regions: unknown[] }>('shapeBuilderRegions')
  const empty = !regions?.regions?.length
  const set = (next: boolean) => {
    setRemove(next)
    void run('shapeBuilder.mode', { mode: next ? 'remove' : 'merge' })
  }
  return (
    <>
      <IconButton size="sm" icon={ShapeBuilderIcon} label={t('Merge regions')} iconSize={18} className="mockup-tool" pressed={!remove} data-tip={t('Merge regions')} onClick={() => set(false)} tooltip="none" />
      <IconButton size="sm" icon={ShapeBuilderMinusIcon} label={t('Remove regions')} iconSize={18} className="mockup-tool" pressed={remove} data-tip={t('Remove regions')} onClick={() => set(true)} tooltip="none" />
      <span className="mockup-pill-divider" style={{ marginRight: 9 }} />
      <span className="mockup-pill-hint">{t(empty ? 'Select overlapping shapes' : remove ? 'Click or drag to remove · ⌥ merges' : 'Click or drag to merge · ⌥ removes')}</span>
      <span className="mockup-pill-divider" style={{ marginRight: 9 }} />
      <Button variant="primary" size="xs" className="mockup-done" data-tip={tip(t('Done'), 'Enter')} onClick={() => tools.select('move')} data-testid="mockup-builder-done">
        {t('Done')}
      </Button>
    </>
  )
}
