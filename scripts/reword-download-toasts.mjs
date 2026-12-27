// Pake announces a download in its own words — "Download successful, saved to
// download directory~" — in English or Chinese only, picked off the system
// language. This rewrites the three English sentences in util.rs to plain ones
// and teaches toast.js to say them in Romanian when Orbit's page is, since the
// page's <html lang> is the language the person actually reads Orbit in.
import { readFileSync, writeFileSync } from 'node:fs';

const UTIL = 'node_modules/pake-cli/src-tauri/src/util.rs';
const TOAST = 'node_modules/pake-cli/src-tauri/src/inject/toast.js';

// Pake's sentence, the one shown instead, and that one in Romanian.
const SENTENCES = [
  ['Start downloading~', 'Download started', 'Descărcarea a început'],
  ['Download successful, saved to download directory~', 'Saved to your Downloads folder', 'Salvat în dosarul Descărcări'],
  ['Download failed, please check your network connection~', 'Download failed. Check your connection.', 'Descărcarea a eșuat. Verifică conexiunea.'],
];

const ANCHOR = '    m.innerHTML = msg;\n';
const ROMANIAN = Object.fromEntries(SENTENCES.map(([, plain, romanian]) => [plain, romanian]));
const SAY = `    const romanian = ${JSON.stringify(ROMANIAN)};
    m.textContent = (document.documentElement.lang.startsWith("ro") && romanian[msg]) || msg;
`;

// Each marker must exist exactly once: a Pake upgrade that rewords or moves them
// has to fail the build here, not ship its own sentences back silently.
const once = (source, marker) => source.indexOf(marker) >= 0 && source.indexOf(marker) === source.lastIndexOf(marker);

let util = readFileSync(UTIL, 'utf8');
for (const [pake, plain] of SENTENCES) {
  // The assignment, not the bare sentence: util.rs repeats one of them in its own unit test.
  const assigned = `_message = "${pake}";`;
  if (!once(util, assigned)) {
    console.error(`${UTIL}: "${pake}" is not assigned where pake 3.15.7 assigns it — check the new util.rs by hand`);
    process.exit(1);
  }
  util = util.replace(assigned, `_message = "${plain}";`);
}

const toast = readFileSync(TOAST, 'utf8');
if (!once(toast, ANCHOR)) {
  console.error(`${TOAST}: the toast is not filled where pake 3.15.7 fills it — check the new toast.js by hand`);
  process.exit(1);
}

writeFileSync(UTIL, util);
writeFileSync(TOAST, toast.replace(ANCHOR, SAY));
console.log(`reworded ${SENTENCES.length} download toasts in ${UTIL} and ${TOAST}`);
