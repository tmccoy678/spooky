# Spooky TSV format

Every input begins with an explicit schema line:

```text
# spooky-schema: 1
```

The first non-comment line must then be this header:

```text
kind	proposition	record_id	status	aliases	refs
```

Each later line has six tab-separated fields.

| Field | Meaning |
|---|---|
| `kind` | `socket`, `checked`, `assembly`, `held`, `pointer`, `credit`, or `frontier` |
| `proposition` | Stable proposition key or hash |
| `record_id` | Stable identifier for this record |
| `status` | Kind-specific status |
| `aliases` | Comma-separated human names or paths; `-` for none |
| `refs` | Comma-separated record ids; `-` for none |

Statuses admitted by the first body:

- `socket`: `materialized`, `leased`, `released`, `expired`;
- `checked`: `proved`, `refuted`;
- `assembly`: `passed`, `pending`;
- `held`: `proved`, `refuted`;
- `pointer`: `published`, `missing`;
- `credit`: `credited`, `missing`;
- `frontier`: `proved`, `refuted`, `open`, `none_checked`, `unknown`.

Proposition keys, record ids, aliases, and references must contain no tabs or
newlines. Spooky does not interpret the proposition text; an upstream process
must supply the stable key.

Spooky rejects an absent or unknown schema version. A future release may add a
new schema, but it will never silently reinterpret a schema-1 record.

