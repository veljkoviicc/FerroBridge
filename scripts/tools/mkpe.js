// Minimal PE64 builder: node mkpe.js <scenario> <out.exe>
// Scenarios: ret42 | avx2 | cpuid
const fs = require('fs');
const scenario = process.argv[2];
const out = process.argv[3];

const code = {
  // loop scenarios: mov ecx, N; {vxors/op}; dec ecx; jnz; vzeroupper; xor eax,eax; ret
  'loop-avx1': 'B980F0FA02' + 'C5F457C1' + 'FFC9' + '75F8' + 'C5F87731C0C3',
  'loop-avx2': 'B980F0FA02' + 'C5F5EFC1' + 'FFC9' + '75F8' + 'C5F87731C0C3',
  'loop5-avx1': 'B9404B4C00' + 'C5F457C1' + 'FFC9' + '75F8' + 'C5F87731C0C3',
  'loop5-avx2': 'B9404B4C00' + 'C5F5EFC1' + 'FFC9' + '75F8' + 'C5F87731C0C3',
  // mov eax, 42; ret
  ret42: 'B82A000000C3',
  // vpxor ymm0,ymm0,ymm0 (AVX2); vzeroupper; xor eax,eax; ret
  avx2: 'C5FDEFC0C5F87731C0C3',
  // CPUID feature check: exit 0 if CPUID reports x86-64-v3-ish (AVX2, BMI1, BMI2, FMA, F16C), 1 if no AVX2, 2 if no leaf 7
  cpuid: [
    'B800000000', '0F A2',             // mov eax,0; cpuid -> eax=max leaf
    '3D07000000', '72 38',             // cmp eax,7; jb no_leaf7 (+0x38)
    '57',                              // push rdi
    'B801000000', '0F A2',             // leaf 1: ECX bits: FMA(12), F16C(29), AVX(28)
    '89 C8', 'C1 E8 1C', 'A9 00200000', '74 26', // mov eax,ecx; shr eax,28; test eax,0x2000? simplified below
    '5F',                              // pop rdi
    '31 C0', 'C3',                     // xor eax,eax; ret
    // no_leaf7:
    'B802000000', 'C3',                // mov eax,2; ret (placeholder)
  ].join(' '),
};
let bytes;
if (scenario === 'cpuid') {
  // Hand-built CPUID test: eax=0 -> max leaf; if <7 exit 2; else leaf 7 subleaf 0 -> ebx bit5 (AVX2), bit3 (BMI1), bit8 (BMI2)
  // exit 0 if all of AVX2/BMI1/BMI2 set, else 1.
  const hex =
    '31 C0' +                 // xor eax,eax
    '0F A2' +                 // cpuid (max leaf in eax)
    '83 F8 07' +              // cmp eax,7
    '7C 20' +                 // jl no_leaf7 (+32)
    'B8 07 00 00 00' +        // mov eax,7
    '31 C9' +                 // xor ecx,ecx
    '0F A2' +                 // cpuid -> ebx
    '89 D8' +                 // mov eax,ebx
    '25 28 01 00 00' +        // and eax, 0x128 (bit8|bit5|bit3)
    '3D 28 01 00 00' +        // cmp eax, 0x128
    '75 03' +                 // jne missing (+3)
    '31 C0' +                 // xor eax,eax
    'C3' +                    // ret
    // missing:
    'B8 01 00 00 00' +        // mov eax,1
    'C3' +                    // ret
    // no_leaf7:
    'B8 02 00 00 00' +        // mov eax,2
    'C3';                     // ret
  bytes = Buffer.from(hex.replace(/\s+/g, ''), 'hex');
} else {
  bytes = Buffer.from(code[scenario], 'hex');
}

const fileAlign = 0x200, sectAlign = 0x1000;
const rawSize = Math.ceil(bytes.length / fileAlign) * fileAlign;
const sizeOfImage = 0x2000; // headers page + one code page
const buf = Buffer.alloc(fileAlign + rawSize);
// DOS header
buf.write('MZ', 0);
buf.writeUInt32LE(0x40, 0x3C);
// PE sig
buf.writeUInt32LE(0x00004550, 0x40);
// COFF header at 0x44
const coff = 0x44;
buf.writeUInt16LE(0x8664, coff);        // machine AMD64
buf.writeUInt16LE(1, coff + 2);         // number of sections
buf.writeUInt16LE(0, coff + 4);         // timestamp
buf.writeUInt32LE(0, coff + 8);         // symbol table
buf.writeUInt32LE(0, coff + 12);        // number symbols
buf.writeUInt16LE(0xF0, coff + 16);     // size optional header
buf.writeUInt16LE(0x0022, coff + 18);   // characteristics: exe | large address aware
// Optional header at 0x58
const opt = coff + 20;
buf.writeUInt16LE(0x20B, opt);          // PE32+
buf.writeUInt8(14, opt + 2);            // linker major
buf.writeUInt32LE(rawSize, opt + 4);    // SizeOfCode
buf.writeUInt32LE(0, opt + 8);          // SizeOfInitializedData
buf.writeUInt32LE(0, opt + 12);         // SizeOfUninitializedData
buf.writeUInt32LE(0x1000, opt + 16);    // AddressOfEntryPoint
buf.writeUInt32LE(0x1000, opt + 20);    // BaseOfCode
buf.writeBigUInt64LE(0x140000000n, opt + 24); // ImageBase
buf.writeUInt32LE(sectAlign, opt + 32); // SectionAlignment
buf.writeUInt32LE(fileAlign, opt + 36); // FileAlignment
buf.writeUInt16LE(6, opt + 40);         // OS version major
buf.writeUInt16LE(6, opt + 48);         // Subsystem version major
buf.writeUInt32LE(0, opt + 44);         // SizeOfImage placeholder -> at +56
buf.writeUInt32LE(fileAlign, opt + 60); // SizeOfHeaders
buf.writeUInt32LE(0, opt + 64);         // CheckSum
buf.writeUInt16LE(3, opt + 68);         // Subsystem console
buf.writeUInt16LE(0x8160, opt + 70);    // DllCharacteristics (DYNAMIC_BASE|NX|HIGH_ENTROPY|TERMINAL_SERVER_AWARE)
buf.writeBigUInt64LE(0x100000n, opt + 72); // StackReserve
buf.writeBigUInt64LE(0x1000n, opt + 80);   // StackCommit
buf.writeBigUInt64LE(0x100000n, opt + 88); // HeapReserve
buf.writeBigUInt64LE(0x1000n, opt + 96);   // HeapCommit
buf.writeUInt32LE(0, opt + 104);           // LoaderFlags
buf.writeUInt32LE(16, opt + 108);          // NumberOfRvaAndSizes
buf.writeUInt32LE(sizeOfImage, opt + 56);  // SizeOfImage
// Section header at opt + 0xF0 = 0x148
const sec = opt + 0xF0;
buf.write('.text\0\0\0', sec, 'ascii');
buf.writeUInt32LE(bytes.length, sec + 8);   // VirtualSize
buf.writeUInt32LE(0x1000, sec + 12);        // VirtualAddress
buf.writeUInt32LE(rawSize, sec + 16);       // SizeOfRawData
buf.writeUInt32LE(fileAlign, sec + 20);     // PointerToRawData
buf.writeUInt32LE(0, sec + 24);             // PointerToRelocations
buf.writeUInt32LE(0, sec + 28);
buf.writeUInt16LE(0, sec + 32);
buf.writeUInt16LE(0, sec + 34);
buf.writeUInt32LE(0x60000020, sec + 36);    // CODE|EXECUTE|READ
bytes.copy(buf, fileAlign);
fs.writeFileSync(out, buf);
console.log(`wrote ${out} (${buf.length} bytes, code ${bytes.length} bytes, entry 0x140001000)`);
