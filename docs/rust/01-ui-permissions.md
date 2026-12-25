# DeckHand UI permissions

The default capability matches only the local main and flyout windows. No remote origins are authorized.

| Grant | Use |
| --- | --- |
| `core:default` | Tauri core defaults, including event listen and unlisten for `deckhand://state`, `deckhand://ui-settings` and `deckhand://navigate`. Event emit and emit-to are also bundled by Tauri. Events are presentation data and never authorize device operations. |

There are no extra plugin or window grants. Rust owns window creation, focus, positioning, blur dismissal and the single-instance callback. The single-instance plugin has no frontend API. The last window closes normally so Tauri exits. There are no shell, filesystem or opener plugins.

## Application commands

- `host_call` checks the core v1 validator before sending a single framed command. Host lifecycle commands are unavailable to webviews. The host still validates requests, workflow definitions and device targets.
- `metrics` sends only `metrics.get`.
- `ui_settings_load` reads only `ui-settings.json` in the same backend-selected directory as the deck. Missing or invalid data yields version 1 with null preferences. The response adds `EffectiveLanguage` based on the preference or Windows UI language.
- `ui_settings_save(settings)` accepts version 1, `Language` (`zh-CN`, `en` or null) and `Theme` (`dark`, `light` or null). After atomic replacement it broadcasts the load response shape to all windows via `deckhand://ui-settings`. The backend computes `EffectiveLanguage` and never persists it.
- `deck_load` and `deck_save` share one DeckStore. The backend chooses the data directory and checks the file before saving. A failed load locks out saves for the lifetime of the store.
- `open_window(kind, view?)` accepts only `main` or `flyout`. Rust validates any supplied view against `^(control|devices|automate|settings)(/[a-z]{1,16})?$` before opening or focusing a window. The flyout always uses `/flyout`. No URL or executable path comes from the webview.
- A new main window loads `/?view=<view>`. An existing main window is restored, focused and sent `deckhand://navigate` with `{"View":"devices/audio"}` for that example view. Omitting the view loads `/` or focuses main without changing views. Both startup and single-instance launches map `--window main` to Control and the legacy `--window studio` to Devices. The legacy flag is unavailable as an IPC kind.

The production CSP limits scripts to local assets and Tauri-generated hashes or nonces. Inline styles support dynamic control positions. Images may use local assets or data URLs. Connections are restricted to self and Tauri IPC. Frames, objects and base URL changes are blocked.

For isolated runs set a unique nonempty `DECKHAND_TEST_INSTANCE` and point both `DECKHAND_DATA_DIR` (app) and `DECKHAND_TEST_DATA_DIR` (host) at a temporary directory. Start the simulated host with `--simulate` before launching the UI. The instance suffix isolates the pipe and the app's single-instance lock. The optional `DECKHAND_HOST_EXE` is a process environment override, never a command argument from the frontend.
