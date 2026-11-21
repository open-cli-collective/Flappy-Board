// Verify the saved Markdown against the renderer's real cell grid, including styled glyphs.
'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const core = require('../../core.js');
const config = core.config({ rows: 6, columns: 22 });
const outputs = JSON.parse(fs.readFileSync(path.join(__dirname, 'outputs.json'), 'utf8'));
const summary = JSON.parse(fs.readFileSync(path.join(__dirname, 'summary.json'), 'utf8'));
const report = { channels: summary.length, datedCases: outputs.length, actualPages: 0, proposedPages: 0, styledCells: 0, truncationWarnings: 0 };
assert.equal(summary.length, 17);
assert.equal(outputs.length, 510);
for (const channel of summary) {
  const cases = outputs.filter(c => c.channelId === channel.id);
  const fixtures = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', channel.id, 'cases.json'), 'utf8'));
  assert.equal(cases.length, 30);
  assert.equal(fixtures.length, cases.length);
  assert.equal(new Set(cases.map(c => c.date)).size, 30);
  const md = fs.readFileSync(path.join(__dirname, `${channel.id}.md`), 'utf8');
  const fences = [...md.matchAll(/```text\n([\s\S]*?)\n```/g)].map(match => match[1].split('\n'));
  // Space includes its existing generic test-button card before the thirty proposals.
  if (channel.id === 'space') {
    const baseline = fences.shift();
    assert.deepEqual(baseline, [
      '+----------------------+',
      '|DEMO/TEST CONTENT     |',
      '|                      |',
      '|TEST SPACE PASSES     |',
      '|                      |',
      '|PLAYBACK FIXTURE      |',
      '|NO LIVE EVENT         |',
      '+----------------------+'
    ]);
  }
  for (const [index, sample] of cases.entries()) {
    const source = fixtures[index];
    for (const field of ['date', 'label', 'provenance']) assert.equal(sample[field], source[field], `${channel.id}: stale generated ${field}`);
    assert.equal(sample.status, source.expected);
    assert.equal(sample.status === 'unimplemented', !channel.implemented);
    for (const [card, proposed] of [
      ...sample.cards.map(card => [card, false]),
      ...(sample.proposal ? [[sample.proposal, true]] : [])
    ]) {
      for (const page of card.parts) {
        const rendered = core.message(page, config);
        assert.deepEqual(rendered.warnings, [], `${channel.id} ${sample.date}: renderer warnings`);
        const expected = ['+----------------------+'];
        for (let row = 0; row < 6; row++) {
          const cells = rendered.base.slice(row * 22, (row + 1) * 22);
          expected.push(`|${cells.map(cell => cell.text).join('')}|`);
        }
        expected.push('+----------------------+');
        assert.deepEqual(fences.shift(), expected, `${channel.id} ${sample.date}: Markdown differs from renderer cells`);
        report[proposed ? 'proposedPages' : 'actualPages']++;
        report.styledCells += rendered.base.filter(cell => cell.textColor).length;
      }
    }
  }
  assert.equal(fences.length, 0, `${channel.id}: unexpected preview fence`);
}
fs.writeFileSync(path.join(__dirname, 'verification.json'), JSON.stringify(report, null, 2) + '\n');
console.log(JSON.stringify(report, null, 2));
