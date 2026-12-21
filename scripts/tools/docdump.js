const fs = require('fs');
const path = require('path');
const dir = 'C:\\compat-research\\sde-external-10.17.0-2026-12-02-win\\doc';
const names = process.argv.slice(2);
function htmlToText(h) {
  h = h.replace(/<script[\s\S]*?<\/script>/gi, ' ').replace(/<style[\s\S]*?<\/style>/gi, ' ');
  h = h.replace(/<br\s*\/?>/gi, '\n').replace(/<\/(p|div|li|h\d|pre|tr)>/gi, '\n');
  h = h.replace(/<[^>]+>/g, '');
  h = h.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&').replace(/&quot;/g, '"').replace(/&#x27;|&#39;/g, "'").replace(/&nbsp;/g, ' ');
  return h.replace(/\r/g, '').replace(/[ \t]+\n/g, '\n').replace(/\n{3,}/g, '\n\n').trim();
}
for (const n of names) {
  const f = path.join(dir, n);
  if (!fs.existsSync(f)) { console.log('MISSING', f); continue; }
  const t = htmlToText(fs.readFileSync(f, 'utf8'));
  console.log('\n================ ' + n + ' (' + t.length + ' chars) ================');
  console.log(t.slice(0, 6000));
}
