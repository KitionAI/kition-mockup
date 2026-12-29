/**
 * The development host (dev.html): opens `public/sample/Sample.kmockup`, or a file chosen in the page.
 * Its in-memory workspace also holds a library file, `libraries/Design System.kmockup` (written by
 * `bindings/wasm/examples/sample_library.rs`), which the editor reads with `host/read` and
 * `host/stamp` like any workspace file; the link chooser (`links/pick`) answers it for "Add library file…".
 * Tests replace it in `window.devHost.files` (a new `version`) to play a library published again.
 */
import { startDevHost } from '@kition/base/dev-host'

startDevHost({
  sample: './sample/Sample.kmockup',
  files: { 'libraries/Design System.kmockup': './sample/libraries/Design System.kmockup' },
  pickable: /^libraries\/[^/]+\.kmockup$|\.(png|jpe?g|gif|svg|webp)$/i,
})

// The editor has the keyboard as soon as it opens: the page gives its frame the focus each
// time the frame loads (the editor then gives it to its own root).
const kitFrame = document.getElementById('kit')
if (kitFrame instanceof HTMLIFrameElement) kitFrame.addEventListener('load', () => kitFrame.contentWindow?.focus())
