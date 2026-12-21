// Static instruction-set census of a PE file using Intel XED's chip-check decoder.
// Usage: node analyze-isas.js <xed.exe> <input.exe> <chip> <out.csv>
// Streams XED output; never writes the full disassembly to disk.
const { spawn } = require('child_process');
const fs = require('fs');
const [xed, input, chip, outCsv] = process.argv.slice(2);
if (!xed || !input || !chip) { console.error('usage: node analyze-isas.js <xed.exe> <input.exe> <chip> [out.csv]'); process.exit(2); }

const isa = new Map();
let total = 0, invalid = 0;
const xedProc = spawn(xed, ['-i', input, '-chip-check', chip], { stdio: ['ignore', 'pipe', 'pipe'] });
let buf = '';
xedProc.stdout.setEncoding('latin1');
xedProc.stdout.on('data', d => {
  buf += d;
  let idx;
  while ((idx = buf.indexOf('\n')) >= 0) {
    const line = buf.slice(0, idx); buf = buf.slice(idx + 1);
    if (!line.startsWith('XDIS')) continue;
    total++;
    // XDIS <addr>: <CATEGORY> <ISA> <HEX> <disasm> [# INVALID-FOR-CHIP]
    const parts = line.trim().split(/\s+/);
    const cat = parts[2], set = parts[3];
    isa.set(set, (isa.get(set) || 0) + 1);
    if (line.includes('INVALID-FOR-CHIP')) invalid++;
  }
});
let err = '';
xedProc.stderr.on('data', d => err += d);
xedProc.on('close', code => {
  const rows = [...isa.entries()].sort((a, b) => b[1] - a[1]);
  console.log(`file=${input} chip=${chip} total_instr=${total} invalid_for_chip=${invalid} isa_sets=${rows.length} xed_exit=${code}`);
  for (const [set, n] of rows.slice(0, 40)) console.log(`  ${set.padEnd(14)} ${String(n).padStart(10)}  ${(100 * n / Math.max(1, total)).toFixed(2)}%`);
  if (outCsv) {
    const lines = ['isa_set,instruction_count,percent'];
    for (const [set, n] of rows) lines.push(`${set},${n},${(100 * n / Math.max(1, total)).toFixed(4)}`);
    fs.writeFileSync(outCsv, lines.join('\n') + '\n');
  }
  if (err.trim()) console.error('xed stderr:', err.trim().slice(0, 1000));
});
