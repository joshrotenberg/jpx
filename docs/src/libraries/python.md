# Python

The `jpx` package on PyPI provides Python bindings to the jpx engine, with
all standard and extension functions. It is built with PyO3 and ships abi3
wheels, so one wheel per platform works on CPython 3.9 and newer.

```bash
pip install jpx
```

## Search and Compile

```python
import jpx

data = {"people": [{"name": "Alice", "age": 30}, {"name": "Bob", "age": 25}]}

jpx.search("people[?age > `28`].name", data)
# ['Alice']

jpx.search("sort_by_expr(&age, people)[*].name", data)
# ['Bob', 'Alice']

expr = jpx.compile("people[*].name")   # compile once, search many times
expr.search(data)
# ['Alice', 'Bob']

jpx.validate("people[*].name")
# {'valid': True, 'error': None}
```

An invalid expression raises `ValueError`.

## Discover Functions

```python
jpx.list_categories()         # 33 categories
jpx.list_functions("String")  # functions in one category
jpx.describe("group_by")      # name, category, signature, description, example
```

## The Engine

`JpxEngine` exposes the full engine: batch evaluation, function introspection,
JSON utilities, and a query store scoped to the engine instance. The JSON
utilities take JSON strings. `JpxEngine(strict=True)` allows standard JMESPath
functions only.

```python
from jpx import JpxEngine

engine = JpxEngine()

engine.evaluate("a.b", {"a": {"b": 1}})
# 1

engine.batch_evaluate(["a", "b"], {"a": 1, "b": 2})
# [{'expression': 'a', 'result': 1, 'error': None}, {'expression': 'b', 'result': 2, 'error': None}]

engine.diff('{"a": 1}', '{"a": 2}')
# [{'op': 'replace', 'path': '/a', 'value': 2}]

engine.stats('{"a": [1, 2, 3]}')
# {'depth': 2, 'key_count': 1, 'root_type': 'object', 'size_bytes': 16, 'size_human': '16 bytes'}

engine.define_query("names", "people[*].name")
engine.run_query("names", data)
# ['Alice', 'Bob']
```

Other methods include `explain`, `paths`, `keys`, `merge`, `patch`,
`format_json`, `search_functions`, and `similar_functions`.

[PyPI](https://pypi.org/project/jpx/) | [Source](https://github.com/joshrotenberg/jpx/tree/main/python)
