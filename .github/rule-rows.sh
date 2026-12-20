#!/usr/bin/env bash
# Whether the column Rows of the table in `design/rules/README.md` says how many decisions each page
# of the rules holds (choice 3185): the rows of the page's table headed `| Topic | Decision | Reason |`,
# one to a line, up to the first line that is not one of them. It fails, naming the page, when a count
# is not the page's, when the table leaves out a page of the folder or names one that is not there,
# and when a page has no such table or more than one. It also holds the list from A to Z of the README
# to the rows (choice 3930): it fails when a row of a page is not in the list, when the list names a
# row that is not there, and when a topic is not under its letter or not in its order. Nothing else
# reads them, and a change of only `design/` runs no test: the job `help` of `linux.yml` runs this on
# every push to `main`. By hand, from the top of the repository, or with the folder of a copy of the
# rules:
#   .github/rule-rows.sh [design/rules]
set -euo pipefail
shopt -s nullglob
# Bytes compared as bytes, in the order of the list as on every machine.
export LC_ALL=C
dir=${1:-design/rules}
readme=$dir/README.md
failed=0
listed=" "

# A failure, at a line when it has one, of the README or of the file it names.
fail() {
  echo "::error file=${3:-$readme}${1:+,line=$1}::$2"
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

# The id of each row of a page's table of decisions, after the row's line and a tab; nothing for a
# row without one.
ids_of() {
  awk '/^\| *Topic *\| *Decision *\| *Reason *\| *$/ { inside = 1; getline; next }
       inside && /^\|/ {
         id = ""
         if (match($0, /<a id="[^"]+"/)) id = substr($0, RSTART + 7, RLENGTH - 8)
         print FNR "\t" id
         next
       }
       { inside = 0 }' "$1"
}

# The topics of the list from A to Z, one to a line: the line of the README, the letter it is under,
# the letter its topic puts it under, the key it is ordered by, its link and its topic, a tab between
# each. The key is the topic without its backquotes and the I in front of the name of an interface
# (`IClosable` is under C), in small letters, and under a letter, its letters, digits and spaces
# alone; under Signs, the signs too. A topic that is not written [topic](link) has ! for the rest.
# Nothing is left empty, since read takes two tabs as one.
topics_of_list() {
  awk '/^## / { inside = ($0 ~ /^## Every topic, A to Z/); next }
       inside && /^\*\*[^*]+\*\* · / {
         rest = $0
         sub(/^\*\*/, "", rest)
         group = substr(rest, 1, index(rest, "**") - 1)
         sub(/^[^*]+\*\* · /, "", rest)
         n = split(rest, entries, " · ")
         for (i = 1; i <= n; i++) {
           entry = entries[i]
           if (entry !~ /^\[/ || !match(entry, /\]\([^)]+\)$/)) {
             print NR "\t" group "\t!\t!\t!\t" entry
             continue
           }
           topic = substr(entry, 2, RSTART - 2)
           link = substr(entry, RSTART + 2, RLENGTH - 3)
           key = topic
           while (match(key, /`I[A-Z]/)) key = substr(key, 1, RSTART) substr(key, RSTART + 2)
           gsub(/`/, "", key)
           first = substr(key, 1, 1)
           want = first ~ /[A-Za-z]/ ? toupper(first) : "Signs"
           key = tolower(key)
           if (want != "Signs") {
             gsub(/[^a-z0-9 ]/, "", key)
             gsub(/  +/, " ", key)
             sub(/^ /, "", key)
             sub(/ $/, "", key)
           }
           print NR "\t" group "\t" want "\t" key "\t" link "\t" topic
         }
       }' "$readme"
}

rows=" "
for path in "$dir"/*.md; do
  page=${path##*/}
  if [[ $page == README.md ]]; then
    continue
  fi
  while IFS=$'\t' read -r line id; do
    if [[ -z $id ]]; then
      fail "$line" "the row has no <a id>, which the list from A to Z links to" "$path"
    else
      rows+="$page#$id "
    fi
  done < <(ids_of "$path")
done

named=" "
before_group=""
before_key=""
before_topic=""
while IFS=$'\t' read -r line group want key link topic; do
  if [[ $want == "!" ]]; then
    fail "$line" "a topic of the list from A to Z is not written [topic](link): $topic"
    continue
  fi
  if [[ $group != "$want" ]]; then
    fail "$line" "\"$topic\" is under $group, where its first letter puts it under $want"
  else
    if [[ $group == "$before_group" && $before_key > $key ]]; then
      fail "$line" "\"$topic\" is out of the order from A to Z under $group: it goes before \"$before_topic\""
    fi
    before_group=$group
    before_key=$key
    before_topic=$topic
  fi
  if [[ $link =~ ^[a-z0-9-]+\.md#[a-z0-9-]+$ ]]; then
    named+="$link "
    if [[ $rows != *" $link "* ]]; then
      fail "$line" "the list from A to Z names $link, which is not a row of a page of $dir"
    fi
  fi
done < <(topics_of_list)

if [[ $named == " " ]]; then
  fail "" "there is no list headed ## Every topic, A to Z, or it names no row"
  exit 1
fi
for row in $rows; do
  if [[ $named != *" $row "* ]]; then
    fail "" "the row $row is not in the list from A to Z"
  fi
done

if [[ $failed != 0 ]]; then
  exit 1
fi
echo "every count of $readme is the number of rows of its page, and every row is in its list from A to Z, in order"
