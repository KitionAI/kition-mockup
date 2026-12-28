// The bottom toolbar in a narrow canvas:
// node tests/hand/toolbar.mjs [chromium|webkit]
// The editor's frame is as wide as Kition gives it: 1164 px in the default window, 924 px in the
// smallest window and 756 px in the default window with AI Chat open (a canvas of 628, 388 and
// 220 px); 696 px leaves the narrowest canvas there is, 160 px. Every button of the toolbar is
// inside the canvas and is what a press at its centre hits, so neither the canvas's edges nor the
// help button take it, nor does the toolbar take the help button's; no divider stands at the edge
// of a row; where the canvas holds the toolbar's one line, it stays one line. A notice shows above
// the toolbar, however tall. A press on a button is the button's, not the ruler guide's or the
// connection's under it (src/canvas/input/order.ts). Prints PASS or FAIL per step.
import { openHand } from './harness.mjs'

const which = process.argv[2] ?? 'chromium'
const { page, kit, designKit, inspect, run, query, step, until, part, finish, settle } = await openHand('hand-toolbar', which)
const by = (id) => kit.getByTestId('design-' + id)

/**
 * The toolbar's box, the canvas cell's, the buttons (the help button too) a press at their centre
 * does not reach, and the dividers shown: how many, and how many of them at the edge of a row.
 */
const toolbar = () => designKit(() => {
  const pill = document.querySelector('[data-testid="design-toolbar"]')
  const cell = document.querySelector('.design-canvas-cell').getBoundingClientRect()
  const box = pill.getBoundingClientRect()
  const buttons = [...pill.querySelectorAll('button')]
  const middle = (item) => {
    const r = item.getBoundingClientRect()
    return r.top + r.height / 2
  }
  const dividers = [...pill.querySelectorAll('.design-pill-divider')].filter((item) => getComputedStyle(item).visibility === 'visible' && item.getBoundingClientRect().height > 0)
  const loose = dividers.filter((item) => [item.previousElementSibling, item.nextElementSibling].some((other) => !other || Math.abs(middle(other) - middle(item)) > 4))
  const unreachable = [...buttons, document.querySelector('[data-testid="design-help"]')].filter((button) => {
    const r = button.getBoundingClientRect()
    const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)
    return r.left < cell.left || r.right > cell.right || !(hit && button.contains(hit))
  }).map((button) => button.getAttribute('aria-label'))
  return { width: box.width, height: box.height, canvas: cell.width, buttons: buttons.length, unreachable, dividers: dividers.length, loose: loose.length }
})
const resize = async (width) => {
  await page.setViewportSize({ width, height: 900 })
  await settle(400)
}
const reachable = async (name, buttons) => {
  const now = await toolbar()
  step(`${name}: every toolbar button can be pressed`, now.buttons === buttons && now.unreachable.length === 0, `canvas ${now.canvas}, ${now.buttons} buttons, not reachable: ${now.unreachable.join(', ') || 'none'}`)
  step(`${name}: no divider stands at the edge of a row`, now.loose === 0, `${now.dividers} shown, ${now.loose} at an edge`)
  return now
}
// Use the frame's touch sizes on the same design, then restore the desktop layout.
const touch = async (width, buttons) => {
  await designKit(() => { document.querySelector('.kui-app').dataset.density = 'touch' })
  try {
    await resize(width)
    await reachable(`${width} px, touch`, buttons)
    const fits = await designKit(() => {
      const pill = document.querySelector('[data-testid="design-toolbar"]')
      const box = pill.getBoundingClientRect()
      const help = document.querySelector('[data-testid="design-help"]').getBoundingClientRect()
      return help.width >= 44 && help.height >= 44 && [...pill.querySelectorAll('button')].every((button) => {
        const r = button.getBoundingClientRect()
        return r.width >= 44 && r.height >= 44 && r.left >= box.left && r.right <= box.right && r.top >= box.top && r.bottom <= box.bottom
      })
    })
    step(`${width} px: every touch target fits inside the toolbar`, fits)
  } finally {
    await designKit(() => { delete document.querySelector('.kui-app').dataset.density })
  }
}
const box = (id) => by(id).boundingBox({ timeout: 5000 })
/** The ruler guides the canvas draws (the engine's chrome). */
const guides = () => designKit(async () => JSON.parse(await window.designKit.invoke('chrome', window.designKit.canvas.current.view().zoom)).guides)
/**
 * Setup, not a gesture: the view at 100 % with document point (`x`, `y`) under the middle of button
 * `id`. Answers that middle and how far off the point is.
 */
const putUnder = async (x, y, id) => {
  const button = await box(id)
  const surface = await kit.getByTestId('kit-canvas-surface').boundingBox()
  const at = { x: button.x + button.width / 2, y: button.y + button.height / 2 }
  await designKit(([x, y, dx, dy]) => {
    const handle = window.designKit.canvas.current
    const area = window.designKit.inspect.area
    handle.zoomTo(1)
    handle.panTo(x - area.x - dx, y - area.y - dy)
  }, [x, y, at.x - surface.x, at.y - surface.y])
  await settle(500)
  const [px, py] = await designKit(([x, y]) => {
    const view = window.designKit.canvas.current.view()
    const area = window.designKit.inspect.area
    return [(x - area.x - view.x) * view.zoom, (y - area.y - view.y) * view.zoom]
  }, [x, y])
  return { ...at, miss: Math.round(Math.hypot(surface.x + px - at.x, surface.y + py - at.y) * 100) / 100 }
}

try {
  await part('default window', async () => {
    await resize(1164)
    const now = await reachable('1164 px', 17)
    step('1164 px: the toolbar is one line', now.width === 554 && now.height === 48 && now.dividers === 1, `${now.width} x ${now.height}, ${now.dividers} divider`)
  })

  await part('either side of the wrap', async () => {
    // Canvases of 610 and 608 px: the narrowest one-line toolbar and the widest wrapped one.
    await resize(1146)
    await reachable('1146 px', 17)
    await resize(1144)
    await reachable('1144 px', 17)
  })

  await part('smallest window', async () => {
    await resize(924)
    const now = await reachable('924 px', 17)
    step('924 px: the divider between the tools and the modes shows in their row', now.dividers === 1, `${now.dividers} shown`)
  })

  await part('narrowest canvas', async () => {
    await resize(696)
    await reachable('696 px', 17)
  })

  await part('touch toolbar', async () => {
    for (const width of [1440, 1164, 924, 696]) await touch(width, 17)
  })

  await part('default window with AI Chat', async () => {
    await resize(756)
    await reachable('756 px', 17)
    // Real presses on the tools that were outside the canvas.
    await by('tool-frame').click({ timeout: 5000 })
    step('756 px: the Frame tool is picked', await until(async () => (await inspect()).tool === 'frame'))
    await by('tool-move').click({ timeout: 5000 })
    step('756 px: the Move tool is picked', await until(async () => (await inspect()).tool === 'move'))
    await by('mode-inspect').click({ timeout: 5000 })
    step('756 px: Inspect opens Dev Mode', await until(async () => (await by('mode-inspect').getAttribute('aria-pressed')) === 'true'))
    // An edit Dev Mode refuses says to switch to Design: the notice leaves that button free.
    await designKit(() => void window.designKit.editor.run('arrange.group'))
    await until(async () => (await by('toast-item').count()) === 1)
    const notice = await box('toast-item')
    const pill = await box('toolbar')
    step('756 px: a notice shows above the toolbar', notice.y + notice.height <= pill.y && notice.y >= 0, `notice ${notice.y} to ${notice.y + notice.height}, toolbar from ${pill.y}`)
    await by('mode-design').click({ timeout: 5000 })
    step('756 px: Design is pressed while the notice shows', await until(async () => (await by('mode-design').getAttribute('aria-pressed')) === 'true') && (await by('toast-item').count()) === 1)
    await by('caret-shape').click({ timeout: 5000 })
    await by('flyout-tool-ellipse').click({ timeout: 5000 })
    step('756 px: a flyout tool is picked', await until(async () => (await inspect()).tool === 'ellipse'))
    await by('tool-move').click({ timeout: 5000 })
    await by('actions').click({ timeout: 5000 })
    const palette = await by('actions-palette').boundingBox({ timeout: 5000 })
    step('756 px: the Actions palette keeps its width, inside the frame', palette.width === 556 && palette.x >= 0 && palette.x + palette.width <= 756 && palette.y >= 0, JSON.stringify(palette))
    await page.keyboard.press('Escape')
  })

  await part('what lies under the toolbar', async () => {
    const { id: pageId } = await run('page.add', { name: 'Under' })
    const from = await run('node.add', { kind: 'frame', parent: pageId, name: 'From', x: 0, y: 0, width: 100, height: 100 })
    const to = await run('node.add', { kind: 'frame', parent: pageId, name: 'To', x: 400, y: 0, width: 100, height: 100 })
    await run('proto.interaction.add', { id: from.id, dest: to.id })
    await run('select.set', { ids: [] })
    if (!(await query('checked')).ids.includes('view.rulers')) await designKit(() => window.designKit.editor.run('view.rulers'))
    await run('guide.add', { vertical: true, offset: 250 })
    await designKit(() => window.designKit.refresh())
    await settle(400)

    // The page's guide runs down through the middle of the Frame button.
    const pageGuides = async () => (await guides()).filter((guide) => guide.page && guide.vertical).map((guide) => ({ offset: guide.offset, selected: Boolean(guide.selected) }))
    const at = await putUnder(250, 50, 'tool-frame')
    const before = await pageGuides()
    step('setup a guide under the Frame button', at.miss < 1 && before.length === 1 && !before[0].selected, `${at.miss} px off, ${JSON.stringify(before)}`)
    await page.mouse.move(at.x, at.y)
    await page.mouse.down()
    await page.mouse.move(at.x + 6, at.y, { steps: 3 })
    await page.mouse.up()
    step('a press on Frame over a guide picks the Frame tool', await until(async () => (await inspect()).tool === 'frame'))
    await settle(400)
    const after = await pageGuides()
    step('the guide under the button is neither selected nor moved', JSON.stringify(after) === JSON.stringify(before), `${JSON.stringify(before)} then ${JSON.stringify(after)}`)
    await by('tool-move').click({ timeout: 5000 })
    await until(async () => (await inspect()).tool === 'move')

    // On the Prototype tab the connection between the frames runs level under the Text button.
    await by('mode-prototype').click({ timeout: 5000 })
    step('setup the connection shows', await until(async () => (await by(`proto-connection-${from.id}-0`).count()) === 1))
    const text = await putUnder(250, 50, 'tool-text')
    step('setup the connection under the Text button', text.miss < 1, `${text.miss} px off`)
    await page.mouse.click(text.x, text.y)
    step('a press on Text over a connection picks the Text tool', await until(async () => (await inspect()).tool === 'text'))
    await settle(400)
    const { selection } = await inspect()
    step('the connection under the button is not opened', selection.length === 0 && (await by('proto-editor').count()) === 0, `selected ${JSON.stringify(selection)}`)
    await by('mode-design').click({ timeout: 5000 })
    await by('tool-move').click({ timeout: 5000 })
    await until(async () => (await inspect()).tool === 'move')
  })

  await part('the other pills', async () => {
    const { page: pageId } = await inspect()
    const { id } = await run('node.add', { kind: 'rectangle', parent: pageId, name: 'Narrow', x: 0, y: 0, width: 100, height: 100 })
    await run('select.set', { ids: [id] })
    await run('vector.edit.begin', {})
    step('vector edit mode starts', await until(async () => Boolean((await inspect()).vectorEdit)))
    await settle()
    // Its eight tools and Done are shorter than the main toolbar: one line in a canvas of 510 px.
    await reachable('756 px, vector edit', 9)
    await resize(1046)
    const line = await reachable('1046 px, vector edit', 9)
    step('1046 px, vector edit: the toolbar is one line', line.height === 48 && line.dividers === 1, `${line.width} x ${line.height}, ${line.dividers} divider`)
    await touch(1046, 9)
    await resize(756)
    await run('vector.edit.end', {})
    await by('caret-pen').click({ timeout: 5000 })
    await by('flyout-tool-shapeBuilder').click({ timeout: 5000 })
    step('the shape builder starts', await until(async () => (await by('builder-done').count()) === 1))
    await settle()
    await reachable('756 px, shape builder', 3)
    await resize(1046)
    const builder = await reachable('1046 px, shape builder', 3)
    step('1046 px, shape builder: the toolbar is one line', builder.height === 48 && builder.dividers === 2, `${builder.width} x ${builder.height}, ${builder.dividers} dividers`)
    await touch(1046, 3)
  })
  await finish()
} catch (error) {
  await finish(error)
}
