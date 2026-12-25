# Third-party notices / 第三方声明

DeckHand is proprietary software (see [LICENSE](LICENSE)). It uses the third-party material listed below, which stays under its own license.

DeckHand 为专有软件（见 [LICENSE](LICENSE)）。下列第三方内容仍适用其各自的许可。

## 1. Packaged dependencies / 打包的依赖库

The Rust crates and npm packages compiled into DeckHand are listed with their full license texts in `THIRD-PARTY-LICENSES.txt`. The installer ships that file, and `npm run licenses` in `rust/app` regenerates it. They are all permissive licenses (MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0), except `option-ext`, which is MPL-2.0. That crate is used unmodified, and its source is available at <https://crates.io/crates/option-ext>.

编译进 DeckHand 的 Rust crate 和 npm 包及其完整许可文本列在 `THIRD-PARTY-LICENSES.txt` 中，该文件随安装包分发；在 `rust/app` 运行 `npm run licenses` 可重新生成。除 `option-ext`（MPL-2.0，未经修改使用，源码见上方链接）外，均为宽松许可。

The C# reference app (`src/`) has no NuGet dependencies.

## 2. Interoperability references / 接口互操作参考

These are not copied code. DeckHand calls Windows interfaces that Microsoft does not document, and the facts needed to call them were learned from the projects below. Our implementation is written independently.

以下不是复制的代码：DeckHand 调用了微软未公开文档的 Windows 接口，调用所需的接口事实参考了下列项目，实现为独立编写。

### SDR white level in HDR mode / HDR 下的 SDR 亮度

Files: `src/DeckHand.Windows/DisplayColor.cs`, `rust/crates/deckhand-win/src/display/color.rs`.

The shared facts are:
- the private `DisplayConfigSetDeviceInfo` request type `0xFFFFFFEE`;
- the layout of its request (header, 32-bit level, 8-bit final flag set to 1);
- the 80–480 nit range.

The level unit (1000 = 80 nits) is documented by Microsoft for `DISPLAYCONFIG_SDR_WHITE_LEVEL`.

- Twinkle Tray, windows-hdr module, MIT License, Copyright (c) 2019 Xander Frangos:
  <https://github.com/xanderfrangos/twinkle-tray/blob/master/src/modules/windows-hdr/windows-hdr.cc>. The full license follows below.
- Twinkle Tray credits ledoge/set_maxtml (GPL-3.0) as the origin of these facts: <https://github.com/ledoge/set_maxtml>. DeckHand contains no code from either project, only the interface facts listed above.

DeckHand does not invoke, require or bundle Twinkle Tray.

### Default audio device / 默认音频设备

Files: `src/DeckHand.Windows/AudioDevices.cs`, `rust/crates/deckhand-win/src/audio/policy.rs`. These files use the undocumented `IPolicyConfig` COM interface: the class ID `870AF99C-171D-4F9E-AF0D-E63DF40C2BC9`, the interface ID `F8679F50-850A-41CF-9C72-430F290290C8` and the position of `SetDefaultEndpoint` in its vtable. These interface facts have been widely published for many years and are not taken from any specific project's code.

## 3. Development-only material / 仅开发使用

`.agents/skills/` and `.claude/skills/` contain instructions for coding assistants. They are not part of DeckHand and are not shipped. Each keeps its own license file:
- `frontend-design`: Apache-2.0;
- `tauri-*`: MIT, Copyright (c) 2026 fxckcode.

`.agents/skills/` 与 `.claude/skills/` 是编码助手使用的说明，不属于 DeckHand 本身，也不随软件分发，各自保留原许可文件。

## Twinkle Tray — MIT License

Copyright (c) 2019 Xander Frangos

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
