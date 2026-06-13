# analytics

Tracks learning activity across the platform. Records `LearningEvent` entries per student and maintains aggregate per-course stats.

## Storage

| Key | Tier | Description |
|---|---|---|
| `Events(Address)` | persistent | Vec of all events for a student |
| `CourseStats(Symbol)` | persistent | Aggregate stats for a course |
| `Admin` | instance | Contract admin address |

TTL: all persistent entries are extended by ~30 days on every write.

## Functions

### `initialize(admin)`

Sets the contract admin. Must be called once after deployment.

- Requires auth from `admin`.

### `record_event(event: LearningEvent)`

Appends a learning event to the student's history and updates the course aggregate stats.

- Requires auth from `event.student`.
- `event_type = "complete"` increments the completion counter in `CourseStats`.

```rust
pub struct LearningEvent {
    pub student: Address,
    pub course_id: Symbol,
    pub event_type: Symbol,   // "complete" | "quiz" | "view"
    pub timestamp: u64,
    pub score: u32,
}
```

### `get_student_events(student) -> Vec<LearningEvent>`

Returns all recorded events for a student. Returns an empty vec if none exist.

### `get_course_completion_rate(course_id) -> CourseStats`

Returns aggregate stats for a course.

```rust
pub struct CourseStats {
    pub total: u32,        // total events recorded
    pub completions: u32,  // events where event_type == "complete"
    pub rate_pct: u32,     // completions * 100 / total (0–100)
}
```

Returns zeroed stats if no events have been recorded for the course.

## Lock behaviour

When the shared contract's global lock is set, `record_event` panics with `"contract is locked"`. Read-only functions are unaffected.

## Example

```bash
stellar contract invoke --id $ANALYTICS_ID -- \
  initialize --admin $ADMIN_ADDRESS

stellar contract invoke --id $ANALYTICS_ID -- \
  record_event --event '{"student":"G...","course_id":"rust101","event_type":"complete","timestamp":1700000000,"score":95}'

stellar contract invoke --id $ANALYTICS_ID -- \
  get_course_completion_rate --course_id rust101
```
