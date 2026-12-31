#!/usr/bin/env python3
"""Writes `large`, the program of `build.py` that shows what a build takes when a program has grown (choice 4563): FILES files of
FUNCTIONS functions each, the same in SG, Go and Rust, some 146,000 lines. Nobody wrote it and nobody would, but its functions are of the
kinds a service is full of: a loop over a list of records, a text put together, something made that may fail, a count in a map, a sort by a
function. In Go each file is a package of its own, as a program of that size is parted there; in Rust it is one crate, in SG one folder.

    python3 trials/large.py FOLDER [FILES FUNCTIONS]
"""
import pathlib, shutil, sys

FILES, FUNCTIONS = 100, 100


def sg(part, functions):
    """A file of SG."""
    text = f"""/// Orders of the part {part}.
struct Order{part} {{
    int number
    string customer
    double price
    List<int> parts
}}

/// Why an order of the part {part} is not made.
union Failure{part} {{
    Empty
    TooLarge(int most)
}}
"""
    calls = ""
    for g in range(functions):
        name = f"{part}x{g}"
        kind = g % 5
        if kind == 0:
            text += f"""
int total{name}(read List<Order{part}> orders, int least) {{
    int sum = 0
    for order in orders {{
        if (order.number >= least) {{
            sum += order.number * {g + 1} + (int)order.parts.length()
        }}
    }}
    return sum
}}
"""
            calls += f"    sum += total{name}(orders, {g})\n"
        elif kind == 1:
            text += f"""
string line{name}(read Order{part} order) {{
    string text = $"{part}.{g}: {{order.number}} for {{order.customer}}".toString()
    if (order.price > {g + 1}.0) {{
        return $"{{text}} at {{order.price}}".toString()
    }}
    return text
}}
"""
            calls += f"    for order in read orders {{\n        sum += (int)line{name}(order).length()\n    }}\n"
        elif kind == 2:
            text += f"""
Result<Order{part}, Failure{part}> made{name}(string customer, int number) {{
    if (customer.length() == 0) {{
        return Error(Failure{part}.Empty)
    }}
    if (number > {1000 + g}) {{
        return Error(Failure{part}.TooLarge(number))
    }}
    var parts = List<int>()
    for i in 0..number % 7 {{
        parts.add(i * number)
    }}
    return Ok(Order{part} {{ number = number, customer = customer, price = {g}.5, parts = parts }})
}}
"""
            calls += f"    match (made{name}(\"c{g}\", seed % 900)) {{\n        Ok(order) => orders.add(order)\n        Error(_) => sum += 1\n    }}\n"
        elif kind == 3:
            text += f"""
int walk{name}(int from, int to) {{
    var seen = HashMap<string, int>()
    for i in from..to {{
        string key = $"k{{i % {g + 3}}}".toString()
        int before = seen.get(key) ?? 0
        seen.add(key, before + i)
    }}
    int sum = 0
    for entry in seen {{
        sum += entry.value + (int)entry.key.length()
    }}
    return sum
}}
"""
            calls += f"    sum += walk{name}(0, {g % 5 + 3})\n"
        else:
            text += f"""
int best{name}(read List<Order{part}> orders, int most) {{
    var numbers = List<int>()
    for order in orders {{
        numbers.add(order.number * {g} % 101)
    }}
    numbers.sortBy((a, b) => b.compare(a))
    int sum = 0
    for number in numbers {{
        if (sum > most) {{
            break
        }}
        sum += number
    }}
    return sum
}}
"""
            calls += f"    sum += best{name}(orders, {g * 10})\n"
    return f"""{text}
int part{part}(int seed) {{
    var orders = List<Order{part}>()
    int sum = seed
{calls}    return sum
}}
"""


def go(part, functions):
    """A package of Go."""
    text = f"""// Package part{part} has the orders of the part {part}.
package part{part}

import (
	"cmp"
	"errors"
	"fmt"
	"slices"
)

type Order struct {{
	number   int32
	customer string
	price    float64
	parts    []int32
}}

// Why an order of the part {part} is not made.
var errEmpty = errors.New("empty")

type tooLarge struct {{
	most int32
}}

func (e tooLarge) Error() string {{
	return fmt.Sprintf("%d is too large", e.most)
}}
"""
    calls = ""
    for g in range(functions):
        kind = g % 5
        if kind == 0:
            text += f"""
func total{g}(orders []Order, least int32) int32 {{
	var sum int32
	for i := range orders {{
		if orders[i].number >= least {{
			sum += orders[i].number*{g + 1} + int32(len(orders[i].parts))
		}}
	}}
	return sum
}}
"""
            calls += f"	sum += total{g}(orders, {g})\n"
        elif kind == 1:
            text += f"""
func line{g}(order *Order) string {{
	text := fmt.Sprintf("{part}.{g}: %d for %s", order.number, order.customer)
	if order.price > {g + 1}.0 {{
		return fmt.Sprintf("%s at %v", text, order.price)
	}}
	return text
}}
"""
            calls += f"	for i := range orders {{\n		sum += int32(len(line{g}(&orders[i])))\n	}}\n"
        elif kind == 2:
            text += f"""
func made{g}(customer string, number int32) (Order, error) {{
	if len(customer) == 0 {{
		return Order{{}}, errEmpty
	}}
	if number > {1000 + g} {{
		return Order{{}}, tooLarge{{number}}
	}}
	var parts []int32
	for i := range number % 7 {{
		parts = append(parts, i*number)
	}}
	return Order{{number: number, customer: customer, price: {g}.5, parts: parts}}, nil
}}
"""
            calls += f"	if order, err := made{g}(\"c{g}\", seed%900); err != nil {{\n		sum++\n	}} else {{\n		orders = append(orders, order)\n	}}\n"
        elif kind == 3:
            text += f"""
func walk{g}(from, to int32) int32 {{
	seen := map[string]int32{{}}
	for i := from; i < to; i++ {{
		key := fmt.Sprintf("k%d", i%{g + 3})
		before := seen[key]
		seen[key] = before + i
	}}
	var sum int32
	for key, value := range seen {{
		sum += value + int32(len(key))
	}}
	return sum
}}
"""
            calls += f"	sum += walk{g}(0, {g % 5 + 3})\n"
        else:
            text += f"""
func best{g}(orders []Order, most int32) int32 {{
	var numbers []int32
	for i := range orders {{
		numbers = append(numbers, orders[i].number*{g}%101)
	}}
	slices.SortStableFunc(numbers, func(a, b int32) int {{ return cmp.Compare(b, a) }})
	var sum int32
	for _, number := range numbers {{
		if sum > most {{
			break
		}}
		sum += number
	}}
	return sum
}}
"""
            calls += f"	sum += best{g}(orders, {g * 10})\n"
    return f"""{text}
func Part(seed int32) int32 {{
	var orders []Order
	sum := seed
{calls}	return sum
}}
"""


def rust(part, functions):
    """A module of Rust."""
    text = f"""//! Orders of the part {part}.
use std::collections::HashMap;

pub struct Order {{
    number: i32,
    customer: String,
    price: f64,
    parts: Vec<i32>,
}}

/// Why an order of the part {part} is not made.
#[allow(dead_code)]
pub enum Failure {{
    Empty,
    TooLarge(i32),
}}
"""
    calls = ""
    for g in range(functions):
        kind = g % 5
        if kind == 0:
            text += f"""
fn total{g}(orders: &[Order], least: i32) -> i32 {{
    let mut sum = 0;
    for order in orders {{
        if order.number >= least {{
            sum += order.number * {g + 1} + order.parts.len() as i32;
        }}
    }}
    sum
}}
"""
            calls += f"    sum += total{g}(&orders, {g});\n"
        elif kind == 1:
            text += f"""
fn line{g}(order: &Order) -> String {{
    let text = format!("{part}.{g}: {{}} for {{}}", order.number, order.customer);
    if order.price > {g + 1}.0 {{
        return format!("{{}} at {{}}", text, order.price);
    }}
    text
}}
"""
            calls += f"    for order in &orders {{\n        sum += line{g}(order).len() as i32;\n    }}\n"
        elif kind == 2:
            text += f"""
fn made{g}(customer: String, number: i32) -> Result<Order, Failure> {{
    if customer.is_empty() {{
        return Err(Failure::Empty);
    }}
    if number > {1000 + g} {{
        return Err(Failure::TooLarge(number));
    }}
    let mut parts = Vec::new();
    for i in 0..number % 7 {{
        parts.push(i * number);
    }}
    Ok(Order {{ number, customer, price: {g}.5, parts }})
}}
"""
            calls += f"    match made{g}(\"c{g}\".to_string(), seed % 900) {{\n        Ok(order) => orders.push(order),\n        Err(_) => sum += 1,\n    }}\n"
        elif kind == 3:
            text += f"""
fn walk{g}(from: i32, to: i32) -> i32 {{
    let mut seen: HashMap<String, i32> = HashMap::new();
    for i in from..to {{
        let key = format!("k{{}}", i % {g + 3});
        let before = seen.get(&key).copied().unwrap_or(0);
        seen.insert(key, before + i);
    }}
    let mut sum = 0;
    for (key, value) in &seen {{
        sum += value + key.len() as i32;
    }}
    sum
}}
"""
            calls += f"    sum += walk{g}(0, {g % 5 + 3});\n"
        else:
            text += f"""
fn best{g}(orders: &[Order], most: i32) -> i32 {{
    let mut numbers = Vec::new();
    for order in orders {{
        numbers.push(order.number * {g} % 101);
    }}
    numbers.sort_by(|a: &i32, b| b.cmp(a));
    let mut sum = 0;
    for number in numbers {{
        if sum > most {{
            break;
        }}
        sum += number;
    }}
    sum
}}
"""
            calls += f"    sum += best{g}(&orders, {g * 10});\n"
    return f"""{text}
pub fn part(seed: i32) -> i32 {{
    let mut orders: Vec<Order> = Vec::new();
    let mut sum = seed;
{calls}    sum
}}
"""


def write(folder, files=FILES, functions=FUNCTIONS):
    """Writes the program into FOLDER, in the folders `sg`, `go` and `rust`, and gives FOLDER."""
    folder = pathlib.Path(folder)
    texts = {}
    for part in range(files):
        texts[f"sg/part{part}.sg"] = sg(part, functions)
        texts[f"go/part{part}/part{part}.go"] = go(part, functions)
        texts[f"rust/src/part{part}.rs"] = rust(part, functions)
    every = range(files)
    texts["sg/main.sg"] = "void main() {\n    int sum = 0\n" + "".join(f"    sum += part{part}({part})\n" for part in every) + "    print(sum)\n}\n"
    texts["go/main.go"] = "package main\n\nimport (\n\t\"fmt\"\n\n" + "".join(f"\t\"large/part{part}\"\n" for part in every) + ")\n\nfunc main() {\n\tvar sum int32\n" + "".join(f"\tsum += part{part}.Part({part})\n" for part in every) + "\tfmt.Println(sum)\n}\n"
    texts["go/go.mod"] = "module large\n\ngo 1.27\n"
    texts["rust/src/main.rs"] = "".join(f"mod part{part};\n" for part in every) + "\nfn main() {\n    let mut sum = 0;\n" + "".join(f"    sum += part{part}::part({part});\n" for part in every) + "    println!(\"{sum}\");\n}\n"
    texts["rust/Cargo.toml"] = "[package]\nname = \"large\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"
    texts["rust/Cargo.lock"] = "version = 4\n\n[[package]]\nname = \"large\"\nversion = \"0.1.0\"\n"
    shutil.rmtree(folder, ignore_errors=True)
    for name, text in texts.items():
        (folder / name).parent.mkdir(parents=True, exist_ok=True)
        (folder / name).write_text(text)
    return folder


if __name__ == "__main__":
    write(sys.argv[1], *map(int, sys.argv[2:4]))
