# Cookbook

Common tasks and the jpx commands that do them, grouped by what you want to get out of the data.

## Extracting Data

Most JSON wrangling starts with pulling out the fields you care about.

### Get a Nested Field

```bash
echo '{"user": {"profile": {"name": "Alice"}}}' | jpx 'user.profile.name'
# "Alice"
```

### Get Multiple Fields

```bash
echo '{"id": 1, "name": "Alice", "email": "a@example.com", "age": 30}' | jpx '{id: id, name: name}'
# {"id": 1, "name": "Alice"}
```

### Get a Field from Every Object in an Array

```bash
echo '[{"name": "Alice"}, {"name": "Bob"}]' | jpx '[*].name'
# ["Alice", "Bob"]
```

### Get with a Default Value

```bash
echo '{"name": "Alice"}' | jpx 'get(@, `"email"`, `"no email"`)'
# "no email"
```

## Filtering

Filter expressions (`[?condition]`) are one of JMESPath's most powerful features. They let you select array elements that match criteria without writing loops.

### Filter by a Condition

```bash
echo '[{"status": "active"}, {"status": "inactive"}]' | jpx '[?status == `"active"`]'
# [{"status": "active"}]
```

### Filter by Multiple Conditions

```bash
echo '[{"age": 25, "active": true}, {"age": 35, "active": true}, {"age": 30, "active": false}]' \
  | jpx '[?age > `30` && active]'
# [{"age": 35, "active": true}]
```

### Filter by Nested Field

```bash
echo '[{"user": {"role": "admin"}}, {"user": {"role": "guest"}}]' | jpx '[?user.role == `"admin"`]'
# [{"user": {"role": "admin"}}]
```

### Check If Field Exists

```bash
echo '[{"name": "Alice", "email": null}, {"name": "Bob"}]' | jpx -c '[?contains(keys(@), `"email"`)]'
# [{"name":"Alice","email":null}]
```

## Transforming

Reshape data to match the structure you need - rename fields, compute new values, or convert between formats.

### Rename Fields

```bash
echo '{"firstName": "Alice", "lastName": "Smith"}' | jpx '{first: firstName, last: lastName}'
# {"first": "Alice", "last": "Smith"}
```

### Add a Computed Field

```bash
echo '{"price": 100, "qty": 3}' | jpx '{price: price, qty: qty, total: multiply(price, qty)}'
# {"price": 100, "qty": 3, "total": 300}
```

### Convert Object Keys to snake_case

```bash
echo '{"firstName": "Alice", "lastName": "Smith"}' | jpx 'snake_keys(@)'
# {"first_name": "Alice", "last_name": "Smith"}
```

### Flatten Nested Structure

```bash
echo '{"user": {"name": "Alice", "address": {"city": "NYC"}}}' | jpx -c 'flatten_keys(@)'
# {"user.name":"Alice","user.address.city":"NYC"}
```

## Arrays

Common operations on lists of items - sorting, deduplication, grouping, and slicing.

### Sort

```bash
echo '[3, 1, 4, 1, 5]' | jpx 'sort(@)'
# [1, 1, 3, 4, 5]
```

### Sort Objects by Field

```bash
echo '[{"name": "Bob", "age": 25}, {"name": "Alice", "age": 30}]' | jpx 'sort_by(@, &name)'
# [{"name": "Alice", "age": 30}, {"name": "Bob", "age": 25}]
```

### Remove Duplicates

```bash
echo '[1, 2, 2, 3, 3, 3]' | jpx 'unique(@)'
# [1, 2, 3]
```

### First/last N items

```bash
echo '[1, 2, 3, 4, 5]' | jpx '[:3]'   # first 3
# [1, 2, 3]

echo '[1, 2, 3, 4, 5]' | jpx '[-2:]'  # last 2
# [4, 5]
```

### Group by Field

```bash
echo '[{"dept": "eng", "name": "Alice"}, {"dept": "eng", "name": "Bob"}, {"dept": "sales", "name": "Carol"}]' \
  | jpx 'group_by(@, `"dept"`)'
# {"eng": [{"dept": "eng", "name": "Alice"}, {"dept": "eng", "name": "Bob"}], "sales": [...]}
```

### Chunk into Batches

```bash
echo '[1, 2, 3, 4, 5, 6, 7]' | jpx 'chunk(@, `3`)'
# [[1, 2, 3], [4, 5, 6], [7]]
```

## Aggregation

Reduce arrays to summary values - counts, sums, averages, and grouped statistics.

### Count

```bash
echo '[1, 2, 3, 4, 5]' | jpx 'length(@)'
# 5
```

### Sum, Average, Min, Max

```bash
echo '[10, 20, 30]' | jpx 'sum(@)'
# 60

echo '[10, 20, 30]' | jpx 'avg(@)'
# 20

echo '[10, 20, 30]' | jpx 'min(@)'
# 10
```

### Count by Group

```bash
echo '[{"status": "active"}, {"status": "active"}, {"status": "inactive"}]' \
  | jpx -c 'group_by(@, `"status"`) | map_values(&length(@), @)'
# {"active":2,"inactive":1}
```

## Strings

Text manipulation - case conversion, splitting, joining, and search/replace.

### Upper/Lower Case

```bash
echo '"hello"' | jpx 'upper(@)'
# "HELLO"
```

### Split and Join

```bash
echo '"a,b,c"' | jpx 'split(@, `","`)'
# ["a", "b", "c"]

echo '["a", "b", "c"]' | jpx 'join(`", "`, @)'
# "a, b, c"
```

### Replace

```bash
echo '"hello world"' | jpx 'replace(@, `"world"`, `"jpx"`)'
# "hello jpx"
```

### Trim Whitespace

```bash
echo '"  hello  "' | jpx 'trim(@)'
# "hello"
```

## Dates

Working with timestamps - get current time, format for display, or calculate durations.

### Current Time

```bash
jpx -n 'now()'
# 1705312200 (Unix timestamp)

jpx -n "format_date(now(), '%Y-%m-%dT%H:%M:%SZ')"
# "2024-01-15T10:30:00Z"
```

### Format a Timestamp

```bash
jpx -n "format_date(now(), '%B %d, %Y')"
# "January 15, 2024"

# From a Unix timestamp
echo '1705312200' | jpx "format_date(@, '%Y-%m-%d')"
# "2024-01-15"
```

### Add Time to a Timestamp

```bash
jpx -n 'date_add(`1705312200`, `7`, `"days"`) | format_date(@, `"%Y-%m-%d"`)'
# "2024-01-22"
```

## Working with Objects

Inspect and manipulate object structure - list keys, pick/omit fields, merge objects.

### Get All Keys

```bash
echo '{"a": 1, "b": 2, "c": 3}' | jpx 'keys(@)'
# ["a", "b", "c"]
```

### Get All Values

```bash
echo '{"a": 1, "b": 2, "c": 3}' | jpx 'values(@)'
# [1, 2, 3]
```

### Pick Specific Keys

```bash
echo '{"a": 1, "b": 2, "c": 3}' | jpx 'pick(@, [`"a"`, `"c"`])'
# {"a": 1, "c": 3}
```

### Omit Specific Keys

```bash
echo '{"a": 1, "b": 2, "c": 3}' | jpx 'omit(@, [`"b"`])'
# {"a": 1, "c": 3}
```

### Merge Objects

```bash
echo '{}' | jpx 'merge({a: `1`}, {b: `2`})'
# {"a": 1, "b": 2}
```

## Cleaning Data

Real-world JSON is messy. These functions help you strip out nulls, empty strings, and other unwanted values.

### Remove Nulls

```bash
echo '{"a": 1, "b": null, "c": 3}' | jpx 'remove_nulls(@)'
# {"a": 1, "c": 3}
```

### Remove Empty Strings

```bash
echo '{"a": "hello", "b": "", "c": "world"}' | jpx 'remove_empty_strings(@)'
# {"a": "hello", "c": "world"}
```

### Compact (Remove All Empty Values)

```bash
echo '{"a": 1, "b": null, "c": "", "d": [], "e": {}}' | jpx 'remove_empty(@)'
# {"a": 1}
```

## Putting It Together

Chain these patterns together for real-world data processing tasks.

### Extract, Filter, Transform, Sort

```bash
echo '[
  {"name": "Alice", "dept": "eng", "salary": 100000},
  {"name": "Bob", "dept": "sales", "salary": 80000},
  {"name": "Carol", "dept": "eng", "salary": 120000}
]' | jpx '[?dept == `"eng"`] | sort_by(@, &salary) | [*].{name: name, salary: salary}'
# [{"name": "Alice", "salary": 100000}, {"name": "Carol", "salary": 120000}]
```

### API Response Processing

```bash
curl -s 'https://api.github.com/users/octocat/repos' \
  | jpx '[?stargazers_count > `100`] | sort_by(@, &stargazers_count) | reverse(@) | [:5] | [*].{name: name, stars: stargazers_count}'
```

### Log Analysis

```bash
echo '[{"level":"error","service":"api"},{"level":"info","service":"worker"}]' \
  | jpx -c '[?level == `"error"`] | group_by(@, &service) | map_values(&length(@), @)'
# {"api":1}
```

## Workflow Tips

jpx has built-in tools to help you build and reuse queries.

### Explore Data Structure First

Before writing a query, see what you're working with:

```bash
printf '%s\n' '{"users":[{"name":"Alice"}]}' > data.json
jpx --paths --types -f data.json
```

```text
.              object{1}
users          array[1]
users[0]       object{1}
users[0].name  string
```

```bash
jpx --stats -f data.json
```

```text

DATA STATISTICS
══════════════════════════════════════════════════

Type:  object
Size:  28 bytes
Depth: 4 levels

Keys:  1

Fields
──────────────────────────────────────────────────
  users                array [1 items]

```

### Find Functions You Need

Search by name, keyword, or task to find candidate functions, best match first. This excerpt shows the first five results.

```bash
jpx --search "date" | sed -n '1,7p'
```

```text
✓ Found 17 functions matching 'date':

  date_add [datetime] - Add time to timestamp
  date_diff [datetime] - Difference between timestamps
  format_date [datetime] - Format timestamp to string
  is_iso_date [validation] - Validate ISO 8601 date format
  parse_date [datetime] - Parse date string to timestamp
```

A task in words works too:

```bash
jpx --search "remove duplicates" | sed -n '1,4p'
```

```text
✓ Found 14 functions matching 'remove duplicates':

  dedupe [array] - Remove consecutive duplicate values (unlike unique, allows non-adjacent duplicates)
  unique [array] - Remove duplicate values
```

```bash
jpx --describe format_date
```

```text
format_date
===========

Type: extension
Category: datetime
Description: Format timestamp to string
Signature: number, string -> string

Example:
  format_date(`1705276800`, '%Y-%m-%d') -> "2024-01-15"
```

### Save Queries to Files

For complex or reusable queries, store them in a `.jpx` file:

```sql
-- queries.jpx

-- :name active-users
-- :desc Get all active users with their email
users[?status == `"active"`].{name: name, email: email}

-- :name error-summary
-- :desc Count errors by service
[?level == `"error"`] | group_by(@, `"service"`) | map_values(&length(@), @)
```

Then run by name:

```bash
jpx -Q queries.jpx:active-users -f data.json

# List available queries
jpx -Q queries.jpx --list-queries
```

```text
Queries in queries.jpx:

  NAME           DESCRIPTION
  -------------  ----------------------------------------
  active-users   Get all active users with their email
  error-summary  Count errors by service

Use: jpx -Q queries.jpx:<query-name> <input>
```

### Use Query Libraries

Many of these cookbook patterns are available as a `.jpx` query library. See [examples/cookbook.jpx](https://github.com/joshrotenberg/jpx/blob/main/examples/cookbook.jpx):

```bash
jpx -Q examples/cookbook.jpx --list-queries
jpx -Q examples/cookbook.jpx:filter-sort-transform data.json
```

See [Query Files](./query-files.md) for more on creating and using query libraries.

### Debug Complex Expressions

When a query isn't working, break it down:

```bash
jpx --explain 'users[?active].name | sort(@)'
```

```text
Expression: users[?active].name | sort(@)
=========================================

Subexpression (a.b):
  ├─ Projection (map over array):
    source:
      ├─ Field: users
    project:
      ├─ Filter condition ([?...]):
        predicate:
          ├─ Field: active
        then:
          ├─ Field: name
  ├─ Function: sort
    arg 1:
      ├─ @ (current node)

```

### Benchmark Performance

Benchmark a query against your input. Timings and throughput depend on the machine and dataset.

```bash
jpx --bench 1000 '[*].{id: id, name: upper(name)}' -f users.json
```

```text

BENCHMARK
════════════════════════════════════════════════════════════

Expression: [*].{id: id, name: upper(name)}
Input size: 43 bytes (1 items)

Warmup: 5 iterations... done
Running: 1000 iterations... done

Results
────────────────────────────────────────
  Iterations:  1,000
  Total time:  3.210 ms

  Mean:        3.210 µs
  Median:      3.250 µs
  Std dev:     232.166 ns

  Min:         2.833 µs
  Max:         4.750 µs
  p95:         3.500 µs
  p99:         4.166 µs

  Throughput:  13.39 MB/s

Distribution
────────────────────────────────────────
      0.00 -     0.00 │██████████████████████        │ 295
      0.00 -     0.00 │███████████                   │ 154
      0.00 -     0.00 │██████████████████████████████│ 395
      0.00 -     0.00 │██████████                    │ 137
      0.00 -     0.00 │                              │ 3
      0.00 -     0.00 │                              │ 5
      0.00 -     0.00 │                              │ 4
      0.00 -     0.00 │                              │ 4
      0.00 -     0.00 │                              │ 1
      0.00 -     0.00 │                              │ 2

```
