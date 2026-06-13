# progress

Course-level progress tracker. Students enroll with a total lesson count and update their completed count. Automatically marks the course complete when all lessons are done.

## Storage

| Key | Tier | Description |
|---|---|---|
| `Progress(Address, Symbol)` | persistent | `CourseProgress` record per student per course |

TTL: extended by ~30 days on every write.

## Data Types

```rust
pub struct CourseProgress {
    pub student: Address,
    pub course_id: Symbol,
    pub completed_lessons: u32,
    pub total_lessons: u32,
    pub completed: bool,
}
```

## Functions

### `enroll(student, course_id, total_lessons)`

Creates a progress record with `completed_lessons = 0` and `completed = false`.

- Requires auth from `student`.
- Panics if `total_lessons == 0`.

### `update_progress(student, course_id, completed_lessons)`

Updates the completed lesson count. Sets `completed = true` when `completed_lessons == total_lessons`.

- Requires auth from `student`.
- Panics with `"not enrolled"` if the student has not called `enroll` first.
- Panics with `"exceeds total lessons"` if `completed_lessons > total_lessons`.

### `get_progress(student, course_id) -> CourseProgress`

Returns the full progress record. Panics with `"not enrolled"` if not found.

### `is_completed(student, course_id) -> bool`

Returns `true` if the course is marked complete. Returns `false` if not enrolled.

## Lock behaviour

When the shared contract's global lock is set, `enroll` and `update_progress` panic with `"contract is locked"`.
