// `core` in Rust: the ordinary operations of `Vec`, `HashMap`, `HashSet`, `String`, the sorts and `Rc`, each
// alone, and two programs that use them together. What each is and why it is here is in ../README.md;
// ../sg/main.sg lists the commands.
//
// A wrong use is told on the standard error, with exit code 2; a file that cannot be read, with 1.

mod collections;
mod draw;
mod lists;
mod maps;
mod owners;
mod page;
mod sessions;
mod sorting;
mod summary;
mod text;
mod texts;

use std::process::ExitCode;

#[cfg(feature = "fast")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

// What an operation gives; `None` for a name that is none.
fn run(operation: &str, count: i64, rounds: i64) -> Option<i64> {
    let work = match operation {
        "list-add" => lists::list_add,
        "list-remove-last" => lists::list_remove_last,
        "list-insert" => lists::list_insert,
        "list-remove-at" => lists::list_remove_at,
        "list-index" => lists::list_index,
        "list-loop" => lists::list_loop,
        "list-index-of" => lists::list_index_of,
        "list-clone" => lists::list_clone,
        "list-clone-texts" => lists::list_clone_texts,
        "sort-numbers" => sorting::sort_numbers,
        "sort-sorted" => sorting::sort_sorted,
        "sort-texts" => sorting::sort_texts,
        "sort-records" => sorting::sort_records,
        "sort-nearly-sorted" => sorting::sort_nearly_sorted,
        "map-add" => maps::map_add,
        "map-find" => maps::map_find,
        "map-miss" => maps::map_miss,
        "map-remove" => maps::map_remove,
        "map-loop" => maps::map_loop,
        "map-count" => maps::map_count,
        "map-add-texts" => maps::map_add_texts,
        "map-find-texts" => maps::map_find_texts,
        "set-add" => maps::set_add,
        "text-write" => texts::text_write,
        "text-join" => texts::text_join,
        "text-find" => texts::text_find,
        "text-split" => texts::text_split,
        "text-replace" => texts::text_replace,
        "text-upper" => texts::text_upper,
        "text-characters" => texts::text_characters,
        "text-to-number" => texts::text_to_number,
        "text-from-number" => texts::text_from_number,
        "text-compare" => texts::text_compare,
        "owner-new" => owners::owner_new,
        "shared-new" => owners::shared_new,
        "shared-share" => owners::shared_share,
        _ => return None,
    };
    let work: fn(i64, i64) -> i64 = work;
    Some(work(count, rounds))
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        [command @ ("summary" | "page"), file] => {
            let told = if command == "summary" { summary::summary(file) } else { page::page(file) };
            if let Err(cause) = told {
                eprintln!("core: {file}: {cause}");
                return ExitCode::from(1);
            }
            return ExitCode::SUCCESS;
        }
        ["sessions", sessions, requests, spread @ ("scattered" | "newest")] => {
            if let (Ok(sessions @ 10..), Ok(requests @ 1..)) = (sessions.parse::<i64>(), requests.parse())
                && sessions % 10 == 0
                && sessions / 10 % 7_919 != 0
            {
                let crowd = sessions::Crowd { sessions, scattered: spread == "scattered" };
                if let Err(cause) = sessions::live(&crowd, requests) {
                    eprintln!("core: {cause}");
                    return ExitCode::from(1);
                }
                return ExitCode::SUCCESS;
            }
        }
        [operation, count, rounds] => {
            if let (Ok(count @ 2..), Ok(rounds @ 1..)) = (count.parse(), rounds.parse())
                && let Some(answer) = run(operation, count, rounds)
            {
                println!("{answer}");
                return ExitCode::SUCCESS;
            }
        }
        _ => {}
    }
    eprintln!("usage: core OPERATION COUNT ROUNDS | summary FILE | page FILE | sessions SESSIONS REQUESTS scattered|newest");
    ExitCode::from(2)
}
