/**
 * The Frame tool's panel (upstream `panels/frame_presets.rs`): frame presets by category (Phone
 * open at first). Choosing one runs `frame.add`, returns to the Move tool and shows the frame.
 */
import { useState } from 'react'
import { useMockupKit, useQuery } from '../kit/hooks'
import { Button, Disclosure } from '@kition/tessera/ui'
import { SectionHeader } from '../ui'

type Preset = { category: string; name: string; width: number; height: number }

/** Which categories are open (one set for the panel). */
const opened = new Map<string, boolean>()

export function FramePresets() {
  const { t, run, viewTo } = useMockupKit()
  const presets = useQuery<Preset[]>('framePresets') ?? []
  const [, redraw] = useState(0)
  const categories = [...new Set(presets.map((p) => p.category))]
  const choose = async (preset: Preset) => {
    await run('frame.add', { preset: preset.name })
    await run('tool.set', { tool: 'move' })
    await viewTo('view.zoomSelection')
  }
  return (
    <div data-testid="mockup-design-panel" data-selection="frame-tool">
      <SectionHeader title={t('Frame')} />
      {categories.map((category) => {
        const open = opened.get(category) ?? category === 'Phone'
        return (
          <Disclosure
            key={category}
            title={t(category)}
            className="mockup-d-preset-group"
            open={open}
            onOpenChange={(next) => {
              opened.set(category, next)
              redraw((v) => v + 1)
            }}
            chevronSize={10}
            triggerProps={{ className: 'mockup-d-preset-cat', 'data-testid': `mockup-design-preset-cat-${category}` }}
          >
            {presets
              .filter((p) => p.category === category)
              .map((p) => (
                <Button key={p.name} variant="ghost" className="mockup-d-preset" onClick={() => void choose(p)} data-testid={`mockup-design-frame-preset-${p.name}`}>
                  <span>{p.name}</span>
                  <span className="mockup-secondary">{`${p.width}×${p.height}`}</span>
                </Button>
              ))}
          </Disclosure>
        )
      })}
    </div>
  )
}
