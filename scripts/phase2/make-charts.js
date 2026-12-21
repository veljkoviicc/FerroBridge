// Generates SVG charts from PERFORMANCE_RESULTS.csv
// usage: node make-charts.js <csv> <outDir>
const fs = require('fs');
const path = require('path');
const csvPath = process.argv[2] || path.join(__dirname, '..', 'PERFORMANCE_RESULTS.csv');
const outDir = process.argv[3] || path.join(__dirname, '..', 'charts');
fs.mkdirSync(outDir, { recursive: true });

function parseCsv(text) {
  const rows = []; let row = []; let field = ''; let inQ = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (inQ) {
      if (c === '"') { if (text[i+1] === '"') { field += '"'; i++; } else inQ = false; }
      else field += c;
    } else if (c === '"') inQ = true;
    else if (c === ',') { row.push(field); field = ''; }
    else if (c === '\n') { row.push(field); field = ''; if (row.some(x => x !== '')) rows.push(row); row = []; }
    else if (c === '\r') {}
    else field += c;
  }
  if (field !== '' || row.length) { row.push(field); if (row.some(x => x !== '')) rows.push(row); }
  const header = rows.shift() || [];
  return rows.map(r => Object.fromEntries(header.map((h, i) => [h.trim(), (r[i] || '').trim()])));
}
const rows = parseCsv(fs.readFileSync(csvPath, 'utf8'));
const num = v => { const n = Number(v); return isFinite(n) && v !== '' ? n : null; };
console.log('rows:', rows.length, 'experiments:', [...new Set(rows.map(r => r.experiment))].join(', '));

const COLORS = { native: '#2e7d32', sde: '#c62828', future: '#1565c0', hsw: '#6a1b9a' };
function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;'); }
function svg(width, height, body, title) {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">
<rect width="100%" height="100%" fill="#ffffff"/>
<text x="${width/2}" y="24" text-anchor="middle" font-family="Segoe UI,Arial" font-size="16" font-weight="bold">${esc(title)}</text>
${body}
</svg>`;
}
function axes(x, y, w, h, yMax, yLabel, ticks = 5) {
  let s = `<line x1="${x}" y1="${y}" x2="${x}" y2="${y+h}" stroke="#333"/><line x1="${x}" y1="${y+h}" x2="${x+w}" y2="${y+h}" stroke="#333"/>`;
  for (let i = 0; i <= ticks; i++) {
    const v = yMax * i / ticks; const yy = y + h - (h * i / ticks);
    s += `<line x1="${x-4}" y1="${yy}" x2="${x+w}" y2="${yy}" stroke="#ddd"/><text x="${x-6}" y="${yy+4}" text-anchor="end" font-family="Segoe UI,Arial" font-size="11">${v.toFixed(v >= 100 ? 0 : 1)}</text>`;
  }
  s += `<text transform="translate(14 ${y + h/2}) rotate(-90)" text-anchor="middle" font-family="Segoe UI,Arial" font-size="12">${esc(yLabel)}</text>`;
  return s;
}
function legend(items, x, y) {
  return items.map((it, i) => `<rect x="${x + i*150}" y="${y}" width="12" height="12" fill="${it.color}"/><text x="${x + 18 + i*150}" y="${y+11}" font-family="Segoe UI,Arial" font-size="12">${esc(it.label)}</text>`).join('');
}
const avg = arr => arr.length ? arr.reduce((a, b) => a + b, 0) / arr.length : 0;
function write(name, content) { fs.writeFileSync(path.join(outDir, name), content); console.log('wrote', name); }

// 1) SDE config matrix (loop5 AVX2): avg ms per config
{
  const data = rows.filter(r => r.experiment === 'sde_config_matrix');
  if (data.length) {
    const groups = [...new Set(data.map(r => r.config.replace(/ rep\d+$/, '')))];
    const vals = groups.map(g => avg(data.filter(r => r.config.replace(/ rep\d+$/, '') === g).map(r => num(r.elapsed_ms)).filter(x => x !== null)));
    const W = 900, H = 420, x0 = 70, y0 = 60, pw = 820, ph = 260;
    const yMax = Math.ceil(Math.max(...vals) / 100) * 100;
    let b = axes(x0, y0, pw, ph, yMax, 'elapsed ms (avg of 3 reps)');
    const bw = pw / groups.length;
    vals.forEach((v, i) => {
      const h = ph * v / yMax; const bx = x0 + i * bw + bw * 0.15;
      b += `<rect x="${bx}" y="${y0 + ph - h}" width="${bw*0.7}" height="${h}" fill="${i === 0 ? '#c62828' : '#1565c0'}"/>`;
      b += `<text x="${bx + bw*0.35}" y="${y0 + ph - h - 5}" text-anchor="middle" font-family="Segoe UI,Arial" font-size="11">${v.toFixed(1)}</text>`;
      const words = groups[i].replace(/\+/g, '+\u200b').split('\n');
      b += `<text x="${bx + bw*0.35}" y="${y0 + ph + 16}" text-anchor="middle" font-family="Segoe UI,Arial" font-size="10" transform="rotate(-10 ${bx + bw*0.35} ${y0 + ph + 16})">${esc(groups[i])}</text>`;
    });
    write('sde_config_matrix_loop5.svg', svg(W, H, b, 'SDE configuration matrix — 5M AVX2 loop (vpxor ymm), avg of 3 runs'));
  }
}

// 2) Startup overhead: native vs SDE ret42
{
  const data = rows.filter(r => r.experiment === 'startup_overhead');
  if (data.length) {
    const groups = [...new Set(data.map(r => r.method))];
    const vals = groups.map(m => avg(data.filter(r => r.method === m).map(r => num(r.elapsed_ms)).filter(x => x !== null)));
    const W = 600, H = 380, x0 = 80, y0 = 60, pw = 480, ph = 240;
    const yMax = Math.ceil(Math.max(...vals) / 100) * 100;
    let b = axes(x0, y0, pw, ph, yMax, 'elapsed ms (avg of 3)');
    const bw = pw / groups.length;
    vals.forEach((v, i) => {
      const h = ph * v / yMax; const bx = x0 + i * bw + bw * 0.2;
      b += `<rect x="${bx}" y="${y0 + ph - h}" width="${bw*0.6}" height="${h}" fill="${groups[i] === 'native' ? COLORS.native : COLORS.sde}"/>`;
      b += `<text x="${bx + bw*0.3}" y="${y0 + ph - h - 6}" text-anchor="middle" font-family="Segoe UI,Arial" font-size="12">${v.toFixed(1)} ms</text>`;
      b += `<text x="${bx + bw*0.3}" y="${y0 + ph + 18}" text-anchor="middle" font-family="Segoe UI,Arial" font-size="12">${esc(groups[i])}</text>`;
    });
    if (vals.length === 2 && vals[0] > 0) b += `<text x="${W/2}" y="${H-20}" text-anchor="middle" font-family="Segoe UI,Arial" font-size="13" font-weight="bold">SDE startup overhead: ${(vals[1]/vals[0]).toFixed(1)}x</text>`;
    write('startup_overhead.svg', svg(W, H, b, 'Process startup overhead — minimal PE (ret 42)'));
  }
}

// 3) Multithread scaling: ops/sec vs threads, native vs SDE
{
  const data = rows.filter(r => r.experiment === 'mt_scaling');
  if (data.length) {
    const methods = [...new Set(data.map(r => r.method))];
    const threads = [...new Set(data.map(r => num(r.threads)))].filter(x => x !== null).sort((a, b) => a - b);
    const W = 860, H = 460, x0 = 90, y0 = 60, pw = 720, ph = 300;
    let yMax = Math.max(...data.map(r => num(r.ops_per_sec) || 0));
    yMax = Math.pow(10, Math.ceil(Math.log10(yMax)));
    const lx = v => x0 + pw * (Math.log2(v) / Math.log2(Math.max(...threads)));
    const ly = v => y0 + ph - ph * (Math.log10(Math.max(v, 1)) / Math.log10(yMax));
    let b = axes(x0, y0, pw, ph, yMax, 'ops/sec (ticks linear shown as log-scaled)', 5);
    // redraw y labels log
    b = b.replace(/<text x="64"[\s\S]*?<\/text>/g, '');
    // simpler: remove old axis labels is hard; draw log labels over
    for (let e = 0; e <= Math.log10(yMax); e++) {
      const yy = ly(Math.pow(10, e));
      b += `<text x="${x0-8}" y="${yy+4}" text-anchor="end" font-family="Segoe UI,Arial" font-size="11">${Math.pow(10, e).toExponential(0)}</text>`;
    }
    threads.forEach(t => { b += `<text x="${lx(t)}" y="${y0+ph+18}" text-anchor="middle" font-family="Segoe UI,Arial" font-size="11">${t}</text>`; });
    b += `<text x="${x0 + pw/2}" y="${y0+ph+42}" text-anchor="middle" font-family="Segoe UI,Arial" font-size="12">threads</text>`;
    methods.forEach((m, mi) => {
      const pts = threads.map(t => { const rr = data.find(r => r.method === m && num(r.threads) === t); return rr ? [lx(t), ly(num(rr.ops_per_sec) || 1)] : null; }).filter(Boolean);
      const color = m === 'native' ? COLORS.native : COLORS.sde;
      b += `<polyline fill="none" stroke="${color}" stroke-width="2.5" points="${pts.map(p => p.join(',')).join(' ')}"/>`;
      pts.forEach(p => b += `<circle cx="${p[0]}" cy="${p[1]}" r="4" fill="${color}"/>`);
    });
    b += legend(methods.map((m, i) => ({ label: m, color: m === 'native' ? COLORS.native : COLORS.sde })), x0, H - 28);
    write('mt_scaling.svg', svg(W, H, b, 'Multithread scaling — xorshift integer loop (SDE only interprets/instruments, no AVX2)'));
  }
}

// 4) Affinity/NUMA: grouped bars by threads+affinity
{
  const data = rows.filter(r => r.experiment === 'mt_affinity');
  if (data.length) {
    const keys = [...new Set(data.map(r => r.affinity + ' / ' + r.threads + 't'))];
    const methods = [...new Set(data.map(r => r.method))];
    const W = Math.max(900, 90 + keys.length * 95), H = 460, x0 = 80, y0 = 60, pw = W - 130, ph = 310;
    let yMax = Math.max(...data.map(r => num(r.ops_per_sec) || 0)) * 1.1;
    let b = axes(x0, y0, pw, ph, yMax, 'ops/sec');
    const gw = pw / keys.length;
    keys.forEach((k, ki) => {
      methods.forEach((m, mi) => {
        const rr = data.find(r => r.method === m && (r.affinity + ' / ' + r.threads + 't') === k);
        if (!rr) return;
        const v = num(rr.ops_per_sec) || 0; const h = ph * v / yMax;
        const bw = gw * 0.7 / methods.length; const bx = x0 + ki * gw + gw * 0.15 + mi * bw;
        b += `<rect x="${bx}" y="${y0 + ph - h}" width="${bw - 2}" height="${h}" fill="${m === 'native' ? COLORS.native : COLORS.sde}"/>`;
      });
      b += `<text x="${x0 + ki * gw + gw/2}" y="${y0 + ph + 16}" text-anchor="middle" font-family="Segoe UI,Arial" font-size="9" transform="rotate(-25 ${x0 + ki * gw + gw/2} ${y0 + ph + 16})">${esc(k)}</text>`;
    });
    b += legend(methods.map(m => ({ label: m, color: m === 'native' ? COLORS.native : COLORS.sde })), x0, H - 28);
    write('mt_affinity.svg', svg(W, H, b, 'CPU affinity / socket placement (NUMA) — xorshift loop ops/sec'));
  }
}

// 5) Client startup comparison (if rows exist)
{
  const data = rows.filter(r => r.experiment && r.experiment.startsWith('rust_client'));
  if (data.length) {
    const W = 900, H = 420, x0 = 100, y0 = 60, pw = 740, ph = 260;
    let yMax = Math.max(...data.map(r => num(r.elapsed_ms) || 0), 1000) * 1.1;
    let b = axes(x0, y0, pw, ph, yMax, 'elapsed ms (launch to Bootstrap Done)');
    const bw = pw / data.length;
    data.forEach((r, i) => {
      const v = num(r.elapsed_ms) || 0; const h = ph * v / yMax; const bx = x0 + i * bw + bw * 0.15;
      b += `<rect x="${bx}" y="${y0 + ph - h}" width="${bw*0.7}" height="${h}" fill="${r.method === 'native' ? COLORS.sde : '#1565c0'}"/>`;
      b += `<text x="${bx + bw*0.35}" y="${y0 + ph - h - 5}" text-anchor="middle" font-family="Segoe UI,Arial" font-size="10">${(v/1000).toFixed(1)} s</text>`;
      b += `<text x="${bx + bw*0.35}" y="${y0 + ph + 16}" text-anchor="middle" font-family="Segoe UI,Arial" font-size="10">${esc(r.config)}</text>`;
    });
    write('client_startup.svg', svg(W, H, b, 'RustClient.exe — launch to main menu (Bootstrap Done)'));
  }
}
