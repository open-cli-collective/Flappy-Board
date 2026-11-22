#!/usr/bin/env node
/* Screenshot backend-rendered cards with the production renderer in headless Chrome.
 *
 *   node examples/capture.cjs <outputs.json> <prefix>
 *
 * <outputs.json> is a channel-preview output file (docs/channel-previews/outputs.json,
 * or an older copy from git). Each case below becomes examples/img/<prefix>-<name>-<part>.jpg.
 * Set CHROME to override the browser binary. Needs macOS sips; no npm dependencies. */
'use strict';
const fs = require('node:fs'), path = require('node:path'), { execFileSync } = require('node:child_process');

const CASES = [
  ['home_weather', '2026-10-13', 'weather-boston-replay'],
  ['home_weather', '2026-10-14', 'weather-clear'],
  ['home_weather', '2026-10-15', 'weather-clear-night'],
  ['home_weather', '2026-10-17', 'weather-fog'],
  ['home_weather', '2026-10-19', 'weather-drizzle-to-rain'],
  ['home_weather', '2026-10-23', 'weather-freezing-rain'],
  ['home_weather', '2026-10-24', 'weather-first-snow'],
  ['home_weather', '2026-10-26', 'weather-thunderstorm-hail'],
  ['home_weather', '2026-10-30', 'weather-windy-front'],
  ['home_weather', '2026-11-04', 'weather-forecast-only'],
  ['aircraft', '2026-10-13', 'aircraft-airliner'],
  ['aircraft', '2026-10-14', 'aircraft-piston'],
  ['aircraft', '2026-10-15', 'aircraft-helicopter'],
  ['aircraft', '2026-10-17', 'aircraft-business-jet'],
  ['aircraft', '2026-10-19', 'aircraft-glider'],
  ['aircraft', '2026-10-21', 'aircraft-balloon'],
  ['aircraft', '2026-10-23', 'aircraft-registration-only'],
  ['aircraft', '2026-10-26', 'aircraft-position-only'],
  ['aircraft', '2026-10-27', 'aircraft-gnss-altitude'],
  ['aircraft', '2026-11-05', 'aircraft-maximum-lengths'],
];

const [source, prefix] = process.argv.slice(2);
if (!source || !prefix) { console.error('usage: capture.cjs <outputs.json> <prefix>'); process.exit(2); }
const chrome = process.env.CHROME || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const outputs = JSON.parse(fs.readFileSync(source, 'utf8'));
const page = 'file://' + path.join(__dirname, 'render.html');
const outDir = path.join(__dirname, 'img');
fs.mkdirSync(outDir, { recursive: true });
const written = [];
for (const [channel, date, name] of CASES) {
  const found = outputs.find(x => x.channelId === channel && x.date === date);
  const card = found?.cards?.[0];
  if (!card) { console.warn(`skip ${name}: no card`); continue; }
  card.parts.forEach((part, index) => {
    const message = { id: part.id, lines: part.lines, cells: part.cells ?? [] };
    const hash = Buffer.from(JSON.stringify(message)).toString('base64url');
    const png = path.join(outDir, `${prefix}-${name}-${index + 1}.png`);
    const file = png.replace(/\.png$/, '.jpg');
    execFileSync(chrome, [
      '--headless=new', '--hide-scrollbars', '--force-device-scale-factor=1',
      '--window-size=1100,600', '--virtual-time-budget=3000',
      `--screenshot=${png}`, `${page}#${hash}`,
    ], { stdio: 'ignore' });
    // Full-size PNGs of the textured board are ~1 MB each; JPEG keeps the repo light.
    execFileSync('sips', ['-s', 'format', 'jpeg', '-s', 'formatOptions', '70', '-Z', '880', png, '--out', file], { stdio: 'ignore' });
    fs.unlinkSync(png);
    written.push(path.relative(process.cwd(), file));
  });
}
console.log(written.join('\n'));
