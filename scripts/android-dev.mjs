import { adbBin, ensureAndroidTargetInteractive } from './android-select.mjs';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const pkg = JSON.parse(readFileSync('app.json', 'utf8')).app.id.trim().replaceAll('-', '_');
if (!/^[A-Za-z0-9_]+(?:[.][A-Za-z0-9_]+)+$/.test(pkg)) throw Error('Invalid Android app.id');
const serial = await ensureAndroidTargetInteractive();
if (!serial) throw Error('Select a connected device with ANDROID_SERIAL');
function run(command, args) {
  const result = spawnSync(command, args, { stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}
run(process.env.EXACT_CLI || 'exact', ['build', 'android', '--profile', 'app-drop']);
run(adbBin(), ['-s', serial, 'install', '-r', '.exact/build/android/app.apk']);
run(adbBin(), ['-s', serial, 'shell', 'monkey', '-p', pkg, '-c', 'android.intent.category.LAUNCHER', '1']);
