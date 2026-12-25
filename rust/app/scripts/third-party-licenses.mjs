// Collect the license texts of every third-party component shipped in the installer.
//
// Rust: crates reachable from deckhand-app and deckhand-host through normal (runtime)
// dependencies on Windows x64. Proc-macros and build/dev dependencies never reach the
// binaries, so they and their subtrees are skipped.
// npm: runtime packages compiled into the frontend bundle and their dependencies.
//
// Usage: node scripts/third-party-licenses.mjs [output-file]
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const appDir = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const workspace = resolve(appDir, '..');
const repoRoot = resolve(workspace, '..');
const output = resolve(process.argv[2] ?? join(appDir, 'src-tauri', 'licenses', 'THIRD-PARTY-LICENSES.txt'));

const LICENSE_FILE = /^(licen[cs]e|copying|notice|unlicense|copyright)([-._].*)?$/i;
const ROOTS = ['deckhand-app', 'deckhand-host'];
const NPM_ROOTS = ['@tauri-apps/api', 'svelte', '@sveltejs/kit'];

function licenseFiles(dir) {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true })
    .filter((e) => e.isFile() && LICENSE_FILE.test(e.name))
    .map((e) => e.name)
    .sort()
    .map((name) => ({ name, text: readFileSync(join(dir, name), 'utf8').replace(/\r\n/g, '\n').trim() }));
}

function rustComponents() {
  const meta = JSON.parse(
    execFileSync(
      'cargo',
      ['metadata', '--format-version', '1', '--locked', '--filter-platform', 'x86_64-pc-windows-msvc'],
      { cwd: workspace, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024 }
    )
  );
  const pkgs = new Map(meta.packages.map((p) => [p.id, p]));
  const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
  const members = new Set(meta.workspace_members);
  const isProcMacro = (p) => p.targets.some((t) => t.kind.includes('proc-macro'));

  const seen = new Set();
  const stack = meta.packages.filter((p) => members.has(p.id) && ROOTS.includes(p.name)).map((p) => p.id);
  if (stack.length !== ROOTS.length) throw new Error(`Missing workspace roots: ${ROOTS.join(', ')}`);
  while (stack.length) {
    const id = stack.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    for (const dep of nodes.get(id)?.deps ?? []) {
      const runtime = dep.dep_kinds.some((k) => k.kind === null);
      const pkg = pkgs.get(dep.pkg);
      if (runtime && pkg && !isProcMacro(pkg)) stack.push(dep.pkg);
    }
  }
  return [...seen]
    .filter((id) => !members.has(id))
    .map((id) => pkgs.get(id))
    .map((p) => ({
      kind: 'crate',
      name: p.name,
      version: p.version,
      license: p.license ?? (p.license_file ? `see ${p.license_file}` : 'unspecified'),
      source: p.repository ?? `https://crates.io/crates/${p.name}`,
      authors: p.authors ?? [],
      files: licenseFiles(dirname(p.manifest_path)),
    }));
}

function npmComponents() {
  const modules = join(appDir, 'node_modules');
  const seen = new Map();
  const stack = [...NPM_ROOTS];
  while (stack.length) {
    const name = stack.pop();
    if (seen.has(name)) continue;
    const dir = join(modules, ...name.split('/'));
    const manifest = join(dir, 'package.json');
    if (!existsSync(manifest)) continue; // optional or platform-specific dependency
    const pkg = JSON.parse(readFileSync(manifest, 'utf8'));
    seen.set(name, {
      kind: 'npm',
      name,
      version: pkg.version,
      license: typeof pkg.license === 'string' ? pkg.license : 'unspecified',
      source:
        (typeof pkg.repository === 'string' ? pkg.repository : pkg.repository?.url) ??
        `https://www.npmjs.com/package/${name}`,
      authors: [pkg.author?.name ?? pkg.author].filter((a) => typeof a === 'string'),
      files: licenseFiles(dir),
    });
    stack.push(...Object.keys(pkg.dependencies ?? {}));
  }
  return [...seen.values()];
}

const components = [...rustComponents(), ...npmComponents()].sort(
  (a, b) => a.kind.localeCompare(b.kind) || a.name.localeCompare(b.name) || a.version.localeCompare(b.version)
);

// Some packages declare a license but ship no text. Use the standard text, credited to
// the package's own authors; MPL/Apache texts carry no copyright line and are shared.
const MIT = `Permission is hereby granted, free of charge, to any person obtaining a copy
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
SOFTWARE.`;
const BSD3 = `Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.
3. Neither the name of the copyright holder nor the names of its contributors
   may be used to endorse or promote products derived from this software
   without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.`;
const shared = (spdx) =>
  components.find((c) => c.license === spdx && c.files.length === 1)?.files[0] ?? null;
for (const c of components.filter((c) => c.files.length === 0)) {
  const holder = `Copyright (c) ${c.authors.length ? c.authors.join(', ') : `the ${c.name} authors`}`;
  const ids = c.license.split(/\s+(?:OR|AND)\s+|[()/]/).map((x) => x.trim()).filter(Boolean);
  if (ids.includes('MIT')) c.files = [{ name: 'MIT (standard text)', text: `MIT License

${holder}

${MIT}` }];
  else if (ids.includes('BSD-3-Clause'))
    c.files = [{ name: 'BSD-3-Clause (standard text)', text: `BSD 3-Clause License

${holder}

${BSD3}` }];
  else {
    const donor = ids.map(shared).find(Boolean);
    if (donor) c.files = [donor];
  }
}

// Identical texts (many crates share one Apache-2.0 file) are printed once.
const texts = new Map();
for (const c of components) {
  c.refs = c.files.map((f) => {
    if (!texts.has(f.text)) texts.set(f.text, { id: `L${texts.size + 1}`, name: f.name });
    return texts.get(f.text).id;
  });
}
const missing = components.filter((c) => c.files.length === 0);

const rule = '='.repeat(78);
const lines = [
  'DeckHand third-party licenses',
  rule,
  '',
  'DeckHand includes the open-source components listed below. Each remains under its',
  'own license; the full texts follow the list. Source code for every component is',
  'available at the address shown, which also satisfies the source-availability',
  'terms of MPL-2.0 components (used unmodified). See THIRD-PARTY-NOTICES.md for',
  'code references that are not packaged dependencies.',
  '',
  `Components: ${components.length} (${components.filter((c) => c.kind === 'crate').length} Rust crates, ${components.filter((c) => c.kind === 'npm').length} npm packages)`,
  '',
  rule,
  'Components',
  rule,
  '',
];
for (const c of components) {
  lines.push(`${c.name} ${c.version} [${c.kind}]`);
  lines.push(`  License: ${c.license}`);
  lines.push(`  Source:  ${c.source}`);
  lines.push(`  Texts:   ${c.refs.length ? c.refs.join(', ') : 'not shipped by the package; see the SPDX license above'}`);
  lines.push('');
}
lines.push(rule, 'License texts', rule, '');
for (const [text, { id, name }] of texts) {
  lines.push(`----- ${id} (${name}) -----`, '', text, '');
}

mkdirSync(dirname(output), { recursive: true });
writeFileSync(output, lines.join('\n'), 'utf8');
console.log(
  `Wrote ${output}: ${components.length} components, ${texts.size} unique texts, ${missing.length} without a license file` +
    (missing.length ? ` (${missing.map((c) => c.name).join(', ')})` : '')
);
if (!existsSync(join(repoRoot, 'THIRD-PARTY-NOTICES.md'))) throw new Error('THIRD-PARTY-NOTICES.md is missing');
