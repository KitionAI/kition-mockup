/** Dev Mode only inspects (`menus.rs` `dev_mode_refuses`): the left panel's edits are refused there with a toast. */
import { toast } from '@kition/tessera/ui'
import type { MockupKit } from '../kit/context'

/** Commands Dev Mode still runs from the left panel (going to a page, selecting, expanding). */
const ALLOWED = new Set(['page.select', 'select.set', 'edit.deselectAll'])

/** Whether Dev Mode refuses `command` (and says so). */
export function devRefuses(mockupKit: Pick<MockupKit, 'ui' | 't'>, command: string): boolean {
  if (mockupKit.ui.rightTab !== 'inspect' || ALLOWED.has(command)) return false
  toast.info(mockupKit.t('Dev Mode only inspects: switch to Design (Shift+D) to edit'))
  return true
}
