# Roadmap

> **Last updated:** 2026-11-27 · **Source:** `features.yaml` (updated 2026-11-27) and the engine's command list

Open work on Kition Mockup, in order. Each item names where its detail lives.

1. **Prove the P0 features end to end:** `mockup.agent.ids`, and the editor by hand: `mockup.editor.first-ten-minutes` (a marquee touching part of a top-level frame, waiting for a maintainer), `mockup.editor.canvas-picking`, `mockup.editor.canvas-input`, `mockup.editor.gesture-cost`, `mockup.editor.system-clipboard`, `mockup.editor.input-method` (each still needs checks on real devices and in Kition Desktop's frame). Detail in [gaps.md](gaps.md), including what the editor still lacks by hand.
2. **Then the P1 features:** `mockup.editor.file-drop`, `mockup.editor.auto-layout-handles`, `mockup.editor.vector-editing`, `mockup.board.whiteboard`, `mockup.comment.threads`, `mockup.component.instances`, `mockup.component.manage`, `mockup.edit.history`, `mockup.file.import-export`, `mockup.guide.manage`, `mockup.image.adjust`, `mockup.layout.auto`, `mockup.library.publish`, `mockup.object.arrange`, `mockup.object.frame-group`, `mockup.object.layers-api`, `mockup.object.transform`, `mockup.page.manage`, `mockup.paint.effects`, `mockup.paint.fill-stroke`, `mockup.proto.interactions`, `mockup.select.layers`, `mockup.shape.primitives`, `mockup.style.manage`, `mockup.text.format`, `mockup.tool.canvas`, `mockup.variable.manage`, `mockup.vector.boolean`, `mockup.vector.edit`, `mockup.version.history`, `mockup.view.display`.
3. **Then the P2 features:** `mockup.app.batch`, `mockup.app.preferences`, `mockup.devmode.handoff`.
4. **Keep the catalogue complete:** every new engine command joins a feature in `features.yaml` with a case; every editor behaviour a person uses joins one with a test in `web/tests/hand/` that does it with real pointer and keys.
