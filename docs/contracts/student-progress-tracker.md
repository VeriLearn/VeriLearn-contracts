# student-progress-tracker

Granular module-level progress tracking within a course. Each module records a score, attempt count, completion flag, and timestamp. Supports upsert (re-recording a module updates the existing record).

## Storage

| Key | Tier | Description |
|---|---|---|
| `Modules(Address, Symbol)` | persistent | `Map<Symbol, ModuleProgress>` per student per course |
| `CourseList(Address)` | persistent | List of course IDs a student has any modules in |

TTL: extended by ~30 days on every write.

## Data Types

```rust
pub struct ModuleProgress {
    pub module_id: Symbol,
    pub score: u32,         // 0–100
    pub attempts: u32,
    pub completed: bool,
    pub completed_at: u64,  // Unix timestamp
}
```

## Functions

### `record_module(student, course_id, module)`

Upserts a `ModuleProgress` record for `(student, course_id, module.module_id)`.

- Requires auth from `student`.
- Panics if `module.score > 100`.
- Adds `course_id` to the student's course list if not already present.

### `get_module(student, course_id, module_id) -> Option<ModuleProgress>`

Returns the module record, or `None` if not recorded.

### `get_course_progress(student, course_id) -> Map<Symbol, ModuleProgress>`

Returns all module records for a student in a course. Returns an empty map if none.

### `completion_percentage(student, course_id) -> u32`

Returns the percentage of modules marked `completed = true` as an integer 0–100.

- Returns `0` if no modules have been recorded.
- Formula: `(completed_count * 100) / total_modules`

## Relationship to `progress` contract

The `progress` contract tracks coarse-grained lesson counts. The `student-progress-tracker` tracks fine-grained module scores and attempts. They are independent — both can be used together or separately.
