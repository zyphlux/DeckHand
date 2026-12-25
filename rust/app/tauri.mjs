import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import cli from '@tauri-apps/cli';

const args = process.argv.slice(2);
// Only packaging requires the host. A clean cargo test or tauri dev must
// not need a previously built release executable in the resource list.
if (args[0] === 'build' || args[0] === 'bundle') {
  const build = ['build', '-p', 'deckhand-host', '--bin', 'deckhand-host', '--message-format=json-render-diagnostics'];
  if (!args.includes('--debug')) build.push('--release');
  const target = args.indexOf('--target');
  if (target >= 0) build.push('--target', args[target + 1]);
  const output = execFileSync('cargo', build, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
  const host = output.trim().split('\n').map(line => JSON.parse(line))
    .find(item => item.target?.name === 'deckhand-host' && item.executable);
  if (!host) throw new Error('Missing deckhand-host executable');
  // Redistributing the binaries requires shipping the license texts with them.
  const licenses = resolve('src-tauri/licenses/THIRD-PARTY-LICENSES.txt');
  execFileSync(process.execPath, ['scripts/third-party-licenses.mjs', licenses], { stdio: 'inherit' });
  args.splice(1, 0, '--config', JSON.stringify({
    bundle: {
      resources: {
        [host.executable]: 'deckhand-host.exe',
        [resolve('../../LICENSE')]: 'LICENSE.txt',
        [resolve('../../THIRD-PARTY-NOTICES.md')]: 'THIRD-PARTY-NOTICES.md',
        [licenses]: 'THIRD-PARTY-LICENSES.txt',
      }
    }
  }));
}
await cli.run(args, 'npm run tauri');
