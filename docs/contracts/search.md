# search

On-chain content indexing and per-user saved search queries.

## Storage

| Key | Tier | Description |
|---|---|---|
| `Index(Symbol)` | persistent | `SearchResult` indexed by content ID |
| `SavedSearch(Address, Symbol)` | persistent | Saved query string, keyed by user + name |
| `SearchCount(Address)` | persistent | Number of searches saved by a user |

TTL: extended by ~30 days on every write.

## Data Types

```rust
pub struct SearchResult {
    pub id: Symbol,
    pub title: Symbol,
    pub relevance: u32,   // always 100 for exact-match results
}
```

## Functions

### `initialize(admin, shared_contract)`

Sets the stored admin address. Requires auth from `admin`. `shared_contract` is optional and enables lock checking when set.

### `index_content(admin, content_id, title)`

Stores a `SearchResult` for `content_id`. Requires auth from `admin` and panics if `admin` is not the stored admin address.

### `search(query) -> Option<SearchResult>`

Performs an exact-match lookup by content ID. Returns `None` if not indexed.

### `save_search(user, name, query)`

Saves a named search query for `user`. Increments `SearchCount(user)`. Requires auth from `user`.

### `get_saved_search(user, name) -> Option<Symbol>`

Returns the saved query string, or `None` if not found.

### `get_search_count(user) -> u32`

Returns how many searches the user has saved. Returns `0` if none.

## Notes

The current search implementation is exact-match (content ID lookup). Full-text search would require off-chain indexing — the on-chain component stores indexed titles for verification and discovery of known content IDs.
