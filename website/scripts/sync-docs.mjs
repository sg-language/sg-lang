// Copies the pages the site takes from the repository's own documents, so they stay as each slice
// leaves them (the rule of keeping everything in step): `design/06-rust-to-sg.md` becomes
// `docs/learn/for-rust.md`. A link to another page copied here stays a link on the site; any other link
// into the repository is made a link to it on GitHub. Run by `npm run build` in `plain/`, before the pages are made.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, normalize, posix, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const site = join(dirname(fileURLToPath(import.meta.url)), '..');
const repo = join(site, '..');
const github = 'https://github.com/sg-language/sg-lang/blob/main';

const pages = [
  {
    from: 'design/06-rust-to-sg.md',
    to: 'docs/learn/for-rust.md',
    title: 'SG for Rust programmers',
    description: 'What a Rust programmer writes, and what SG writes for it.',
  },
];

// The site holds what a developer using SG needs; the documents copied here are also the repository's record,
// with the choice behind each line and how it got there. So the copy leaves out:
// - what lies between `<!-- site: leave out -->` and `<!-- site: end -->`: paragraphs, lists, tables or
//   sections, with each marker on a line of its own; or a part of one line (a sentence, a part of a table's
//   cell), with both markers on that line, which GitHub does not show either;
// - the numbers of choices and slices: `(1603)`, `(choice 1606; ...)`, `(slice 199, choice 2064)`,
//   `(1813-1822)`, and `, choice 2078` or `, choices 2073 to 2075` inside a parenthesis or a sentence.
// Text in `code` is left as it is.
const leaveOut = /^<!-- site: leave out -->\n[\s\S]*?^<!-- site: end -->\n+/gm;
const leaveOutInLine = / ?<!-- site: leave out -->.*?<!-- site: end -->/g;
const choiceInParens = / ?\((?:(?:choices?|slices?) )?\d{4}\b(?!-\d\d-)[^()]*\)| ?\(slices? \d+\b[^()]*\)/g;
const choiceInSentence = /,? (?:(?:since|by|after|in) )?(?:the )?choices? \d{4}(?:(?:,| and| to|-|–) ?\d{4})*/g;

const forSite = (text) => {
  const kept = text.replace(leaveOut, '').replace(leaveOutInLine, '');
  if (/<!-- site: (leave out|end) -->/.test(kept)) throw new Error('a `site: leave out` marker without its pair');
  return kept
    .split(/(```[\s\S]*?```|`[^`\n]*`)/)
    .map((part) => (part.startsWith('`') ? part : part.replace(choiceInParens, '').replace(choiceInSentence, '')))
    .join('');
};

// The page of the site each copied document becomes, by its path in the repository.
const copied = new Map(pages.map((page) => [page.from, page.to]));

for (const page of pages) {
  const folder = dirname(page.from);
  let text = forSite(readFileSync(join(repo, page.from), 'utf8'));
  // `[text](04-decisions.md)` and `[text](../interpreter/README.md)`: to the page on the site when it is
  // copied too, else to the file on GitHub. Only outside code: `byte[16](255)` is not a link.
  text = text
    .split(/(`[^`\n]*`)/)
    .map((part) =>
      part.startsWith('`')
        ? part
        : part.replace(/\]\((?!https?:|#|mailto:)([^)\s]+)\)/g, (_, target) => {
            const [path, anchor] = target.split('#');
            const inRepo = relative(repo, normalize(join(repo, folder, path))).split('\\').join('/');
            const hash = anchor ? `#${anchor}` : '';
            if (copied.has(inRepo)) {
              return `](${posix.relative(posix.dirname(page.to), copied.get(inRepo))}${hash})`;
            }
            return `](${github}/${inRepo}${hash})`;
          }),
    )
    .join('');
  const front = [
    '---',
    `title: ${page.title}`,
    `description: ${page.description}`,
    ...(page.position === undefined ? [] : [`sidebar_position: ${page.position}`]),
    `custom_edit_url: ${github.replace('/blob/', '/edit/')}/${page.from}`,
    '---',
    '',
  ].join('\n');
  // A table cell may hold `<` and `{`, which MDX would read as JSX: the page is read as plain Markdown.
  mkdirSync(dirname(join(site, page.to)), { recursive: true });
  writeFileSync(join(site, page.to), `${front}\n<!-- Made from ${page.from} by scripts/sync-docs.mjs: change that file, not this one. -->\n\n${text}`);
}
