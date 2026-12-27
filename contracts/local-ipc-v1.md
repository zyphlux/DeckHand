# M1 本地协议

实现：src/DeckHand.Host/PipeProtocol.cs；数据模型：Domain/Models.cs。

传输：当前用户权限的 Named Pipe，名称包含用户 SID 的 SHA-256 前缀和 Windows 会话 ID。每次连接一个请求/一个响应；不开放 TCP 端口。长度帧为 4 字节 little-endian int32 + UTF-8 JSON，最大 1 MiB。

JSON 当前使用 .NET 属性名大小写：Id、Type、ResourceId、Value、Version。字段名大小写敏感；不能直接套用尚未实现的 HTTP 草案。

```json
{"Id":"945b9bf5-b520-4f01-a23a-4cc0489b9e74","Type":"display.brightness.set","ResourceId":"display-device-path","Value":50,"Version":1}
```

响应含 Id、Success、Code、Message、State、Value。State 含 Epoch、Sequence、ObservedAt、Devices。请求设置成功后，Value 为已回读/量化的百分比；State 为主机观测快照。

If a step fails during a scene or multi-step action run, the failure reply also includes fresh `State` and `Value` equal to the number of completed steps.

动作：state.get、audio.volume.set、audio.output.set、display.brightness.set、display.sdrWhiteLevel.set、bluetooth.connect、bluetooth.disconnect。生命周期动作 host.ping/host.stop 由主机处理。

M2 增量：audio.input.set、audio.input.volume.set、audio.mute.set、audio.input.mute.set、metrics.get；静音值仅允许 0/1。action.save/run/delete 与 scene.save/run/delete 管理本地保存动作，配置通过 Command.Action / Command.Scene 传入；执行按 ResourceId 引用已保存项。此配置写入只存在于当前用户本地 IPC，不应直接作为未来手机端接口暴露。性能响应使用 Reply.Metrics，不触发全套显示器读取。

约束：未知动作、错误版本、空资源和范围外数值拒绝。单主机串行执行，排队超过 2 秒返回 BUSY；客户端请求超时 35 秒，不自动重放。显示器工作进程限时 10 秒，超时终止并报告未确认。窗口侧滑块合并请求 220 ms。

去重范围：同一主机 epoch 内最近 256 个已处理请求，按命令 GUID 匹配；相同 ID 不同参数返回 ID_CONFLICT。该缓存不跨主机重启，不能用于自动重试副作用操作。命令错误可能是执行后的读回失败，使用 UNKNOWN 避免声称操作未发生。

## v1.1 additions

On a fresh connection send one valid command with a new GUID, `Type: "state.subscribe"` and `Version: 1`. The host immediately returns a normal framed Reply with the subscription Id, Success true, Code "OK" and a complete State. Keep reading the same connection for further replies in this format. All other v1 requests remain one-shot.

Device notifications and successful writes drive updates. Snapshots are coalesced to the latest state at most once per 100 ms. Sequence may skip values. Close the connection to unsubscribe. Up to eight streams are accepted (BUSY at capacity). The host drops disconnected clients and writes stalled for two seconds. Reconnect with a fresh Id for a new snapshot.

## v1.2 additions

The [quick panel contract, section 4](../docs/rust/02-quick-panel.md#4-protocol-additions-v12-additive) defines the exact fields and arguments. Keep Version 1 and the v1.1 subscription framing and 100 ms coalescing. Every successful write returns fresh State and schedules a push. Unused ResourceId and Value are absent or null.

- `audio.app.volume.set` (0–100) and `audio.app.mute.set` (0/1) take the app Id from Apps. A process can own multiple active sessions.
- `media.playpause`, `media.next`, `media.previous`, `system.lock` and `system.display.off` take no arguments.
- `display.hdr.set` takes a display Id and 0/1. `system.awake.set` takes only 0/1 and lasts at most until host exit.
- `power.mode.set` takes efficiency, balanced or performance in ResourceId.
- `launch.run` takes an existing absolute path or http, https or ms-settings URL in ResourceId (up to 2048 UTF-16 units, no control characters). This local operation opens the target without additional arguments.

Devices adds Apps (default []), Media and Power (default null), and KeepAwake (default false). Display items add HdrSupported. Color.Mode remains the current display mode.

## v1.3 additions

- `launch.run` also accepts `shell:AppsFolder\<id>` in ResourceId (prefix case-insensitive), the form the Start menu's All apps list uses for desktop programs, packaged Store apps and store-launcher games. The id must be non-empty, have no surrounding whitespace, no `* ? < > | "` or control characters, and no `..` path segment. The host opens it with the shell's default verb and no arguments, like the other targets.
- `deck.json` launch tiles may store the same form in Target. Older hosts reject such tiles, so the profile stays readable only by v1.3 or later.
