#!/usr/bin/env bash
# Whether the column Rows of the table in `design/rules/README.md` says how many decisions each page
# of the rules holds (choice 3185): the rows of the page's table headed `| Topic | Decision | Reason |`,
# one to a line, up to the first line that is not one of them. It fails, naming the page, when a count
# is not the page's, when the table leaves out a page of the folder or names one that is not there,
# and when a page has no such table or more than one. Nothing else reads the counts, and a change of
# only `design/` runs no test: the job `help` of `linux.yml` runs this on every push to `main`. By
# hand, from the top of the repository, or with the folder of a copy of the rules:
#   .github/rule-rows.sh [design/rules]
set -euo pipefail
shopt -s nullglob
dir=${1:-design/rules}
readme=$dir/README.md
failed=0
listed=" "

# A failure, at a line of the README when it has one.
fail() {
  echo "::error file=$readme${1:+,line=$1}::$2"
  failed=1
}

# The rows of the table of pages, each after its line in the README and a tab.
rows_of_pages() {
  awk '/^\| *Page *\| *What it decides *\| *Rows *\| *$/ { inside = 1; getline; next }
       inside && /^\|/ { print NR "\t" $0; next }
       { inside = 0 }' "$readme"
}

# How many tables of decisions the page has, and how many rows they hold.
rows_of() {
  awk '/^\| *Topic *\| *Decision *\| *Reason *\| *$/ { tables++; inside = 1; getline; next }
       inside && /^\|/ { rows++; next }
       { inside = 0 }
       END { print tables + 0, rows + 0 }' "$1"
}

while IFS=$'\t' read -r line row; do
  page=$(sed -nE 's/^\| *\[[^]]*\]\(([a-z0-9-]+\.md)\) *\|.*/\1/p' <<<"$row")
  said=$(sed -nE 's/.*\| *([0-9]+) *\| *$/\1/p' <<<"$row")
  if [[ -z $page || -z $said ]]; then
    fail "$line" "a row of the table names no page or no count: $row"
    continue
  fi
  listed+="$page "
  if [[ ! -f $dir/$page ]]; then
    fail "$line" "the table names $page, which is not in $dir"
    continue
  fi
  read -r tables rows < <(rows_of "$dir/$page")
  if [[ $tables != 1 ]]; then
    fail "$line" "$page has $tables tables headed | Topic | Decision | Reason |, where it should have one"
  elif [[ $rows != "$said" ]]; then
    fail "$line" "$page has $rows rows, and the table says $said"
  fi
done < <(rows_of_pages)

if [[ $listed == " " ]]; then
  fail "" "there is no table headed | Page | What it decides | Rows |"
  exit 1
fi
for path in "$dir"/*.md; do
  page=${path##*/}
  if [[ $page != README.md && $listed != *" $page "* ]]; then
    fail "" "$page is not in the table of pages"
  fi
done

if [[ $failed != 0 ]]; then
  exit 1
fi
echo "every count of $readme is the number of rows of its page"
