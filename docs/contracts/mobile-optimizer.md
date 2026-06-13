# mobile-optimizer

Supports offline-first mobile clients by caching content metadata on-chain. Each entry stores a content ID, data hash (for integrity verification), compression flag, and cache timestamp.

## Storage

| Key | Tier | Description |
|---|---|---|
| `Cache(Symbol)` | persistent | `CachedContent` entry per content ID |
| `Admin` | instance | Contract admin address |
| `GasLimit` | instance | Gas budget for on-chain operations |

TTL: cache entries are extended by ~30 days on every write.

## Data Types

```rust
pub struct CachedContent {
    pub content_id: Symbol,
    pub data_hash: Bytes,    // SHA-256 or similar hash for integrity check
    pub compressed: bool,    // whether the content is compressed
    pub cached_at: u64,      // Unix timestamp of cache time
}
```

## Functions

### `initialize(admin, gas_limit)`

Sets the admin address and gas budget. Panics if `gas_limit == 0`.

### `cache_content(caller, content)`

Stores or overwrites a cache entry. Requires auth from `caller`.

### `get_cached(content_id) -> Option<CachedContent>`

Returns the cached entry, or `None` if not present or invalidated.

### `invalidate_cache(admin, content_id)`

Removes a cache entry. Requires auth from `admin` and verifies the caller is the stored admin.

### `get_gas_limit() -> u32`

Returns the configured gas limit.

## Mobile client workflow

```
Mobile client requests content
        │
        ▼
get_cached(content_id) ──► Some(entry) → verify data_hash, serve compressed/uncompressed
        │
        None → fetch from CDN → cache_content(caller, entry)
```

The data hash allows the client to verify content integrity without trusting the CDN.
