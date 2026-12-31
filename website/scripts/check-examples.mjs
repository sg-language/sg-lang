// Runs every program of SG on the pages of the site, so a page never shows code that the language no
// longer takes (the rule of keeping everything in step). A block ```sg is a whole program: it must
// run and end with code 0, and a ```text block after it, before the next code, is what it prints.
// ```sg error must be refused by the checker, and ```sg panic must stop when it runs (a panic, or a
// `main` that ends with an error); for both the ```text after it is how the output starts. ```sg test runs
// its tests (`sg test`). A program of several files is a block for each, its path in `title`
// (`title="shop/orders/routes.sg"`): the folder its first name gives is the program, run as `sg shop` once
// the last of its files on the page is written, and the ```text after that last file is what it prints; its
// word (`test`, `error`, `panic`) is on that last block. ```sg nocheck is not run: a part of a program, one
// that needs files of another kind beside it (a C file), or a server that serves until it is stopped; keep
// those few. A program that does not end within two minutes fails. A program of one block is written as
// `example.sg` in a folder of its own, so the messages name that file; the files of a program of several, in
// a folder of the page's own. A program names the types of `std` (`Json`, `Regex`) with no line, as any
// program does. The root README of the repository is held to the same rules. `plain/check.mjs`
// runs the pages of the words and the front page. `SG` names the sg program (../interpreter/target/release/sg by default).
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, normalize, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const site = join(dirname(fileURLToPath(import.meta.url)), '..');
const sg = process.env.SG || join(site, '..', 'interpreter', 'target', 'release', 'sg');
const work = mkdtempSync(join(tmpdir(), 'sg-site-'));
process.on('exit', () => rmSync(work, { recursive: true, force: true }));
function pages(folder) {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    return statSync(path).isDirectory() ? pages(path) : name.endsWith('.md') ? [path] : [];
  });
}

// A program that does not end within two minutes fails, so that one that serves for ever (a server
// with no stop) does not hold the whole check.
const most = 120000;
// What a run may write: the C of a program of HTTP (`emit-c`, for a block marked `panic`) is
// several megabytes, past the megabyte Node keeps by default.
const room = 64 * 1024 * 1024;

function run(args, cwd = work) {
  try {
    return { code: 0, text: execFileSync(sg, args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], timeout: most, maxBuffer: room, killSignal: 'SIGKILL' }) };
  } catch (error) {
    if (error.code === 'ETIMEDOUT' || error.signal === 'SIGKILL') {
      return { code: 1, text: `did not end within ${most / 1000} s: mark it \`sg nocheck\` or give it an end\n` };
    }
    return { code: error.status ?? 1, text: `${error.stdout ?? ''}${error.stderr ?? ''}` };
  }
}

// The path of a file of a program of several, from its block's `title`: a path inside the page's folder, its
// first name the program's folder.
function fileOf(block) {
  const title = /(?:^|\s)title="([^"]+)"/.exec(block.meta)?.[1];
  if (title === undefined) return null;
  const path = normalize(title);
  if (path.startsWith('..') || path.startsWith('/') || !path.includes('/') || !path.endsWith('.sg')) {
    throw new Error(`a file of a program is a path inside its folder, as \`shop/main.sg\`: ${title}`);
  }
  return { path, folder: path.split('/')[0] };
}

let failures = 0;
let programs = 0;
let pageCount = 0;
for (const page of [...pages(join(site, 'docs')), join(site, '..', 'README.md')]) {
  const text = readFileSync(page, 'utf8');
  const blocks = [...text.matchAll(/^```(\w+)([^\n]*)\n([\s\S]*?)^```$/gm)].map((match) => ({ lang: match[1], meta: match[2].trim(), body: match[3] }));
  pageCount += 1;
  const own = join(work, `page-${pageCount}`);
  blocks.forEach((block, at) => {
    if (block.lang !== 'sg') return;
    const kind = block.meta.replace(/(?:^|\s)title="[^"]*"/, '').trim().split(/\s+/)[0];
    const file = kind === 'nocheck' ? null : fileOf(block);
    let target = 'example.sg';
    let cwd = work;
    if (file) {
      mkdirSync(dirname(join(own, file.path)), { recursive: true });
      writeFileSync(join(own, file.path), block.body);
      // The program runs once the last of its files on the page is written.
      const later = blocks.slice(at + 1).some((other) => other.lang === 'sg' && !/^nocheck\b/.test(other.meta) && fileOf(other)?.folder === file.folder);
      if (later) return;
      target = file.folder;
      cwd = own;
    } else {
      writeFileSync(join(work, 'example.sg'), block.body);
    }
    programs += 1;
    if (kind === 'nocheck') return;
    const result = run(kind === 'test' ? ['test', target] : [target], cwd);
    const next = blocks[at + 1];
    const shown = next && next.lang === 'text' ? next.body.trimEnd() : null;
    const name = file ? `${relative(site, page)}, the program ${file.folder}/` : `${relative(site, page)}, program ${programs}`;
    // An error is refused before the program runs; a panic is a program the checker takes.
    if (kind === 'error' || kind === 'panic') {
      const checked = run(['emit-c', target], cwd).code === 0;
      if (checked !== (kind === 'panic')) {
        failures += 1;
        console.error(`${name}: marked \`${kind}\`, but the checker ${checked ? 'takes' : 'refuses'} it`);
        return;
      }
      if (result.code === 0) {
        failures += 1;
        console.error(`${name}: should be refused, and ran:\n${result.text}`);
      } else if (shown !== null && !result.text.startsWith(shown)) {
        failures += 1;
        console.error(`${name}: the message differs.\nshown:\n${shown}\ngiven:\n${result.text}`);
      }
    } else if (result.code !== 0) {
      failures += 1;
      console.error(`${name}: ended with code ${result.code}:\n${result.text}`);
    } else if (shown !== null && result.text.trimEnd() !== shown) {
      failures += 1;
      console.error(`${name}: prints otherwise.\nshown:\n${shown}\ngiven:\n${result.text}`);
    }
  });
}
console.log(`${programs} programs of SG on the pages, ${failures} wrong`);
process.exit(failures === 0 ? 0 : 1);
