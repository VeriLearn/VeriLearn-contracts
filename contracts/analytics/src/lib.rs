#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol, Vec};

const EVENTS_TTL_BUMP: u32 = 518400; // ~30 days in ledgers

#[contracttype]
#[derive(Clone)]
pub struct LearningEvent {
    pub student: Address,
    pub course_id: Symbol,
    pub event_type: Symbol,
    pub timestamp: u64,
    pub score: u32,
}

/// Aggregate stats returned by `get_course_completion_rate`.
#[contracttype]
#[derive(Clone)]
pub struct CourseStats {
    pub total: u32,
    pub completions: u32,
    pub rate_pct: u32,
}

#[contracttype]
pub enum DataKey {
    Events(Address),
    CourseStats(Symbol),
    Admin,
    SharedContract,
}

#[contract]
pub struct AnalyticsContract;

#[contractimpl]
impl AnalyticsContract {
    /// `shared_contract`: address of the deployed `shared` contract, or `None` to
    /// disable lock checking (useful in tests that don't deploy `shared`).
    pub fn initialize(env: Env, admin: Address, shared_contract: Option<Address>) {
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        if let Some(addr) = shared_contract {
            env.storage()
                .instance()
                .set(&DataKey::SharedContract, &addr);
        }
    }

    pub fn record_event(env: Env, event: LearningEvent) {
        event.student.require_auth();
        Self::assert_not_locked(&env);

        let key = DataKey::Events(event.student.clone());
        let mut events: Vec<LearningEvent> = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or(Vec::new(&env));
        events.push_back(event.clone());
        env.storage().persistent().set(&key, &events);
        env.storage()
            .persistent()
            .extend_ttl(&key, EVENTS_TTL_BUMP, EVENTS_TTL_BUMP);

        let stats_key = DataKey::CourseStats(event.course_id.clone());
        let mut stats: CourseStats =
            env.storage()
                .persistent()
                .get(&stats_key)
                .unwrap_or(CourseStats {
                    total: 0,
                    completions: 0,
                    rate_pct: 0,
                });
        stats.total += 1;
        if event.event_type == Symbol::new(&env, "complete") {
            stats.completions += 1;
        }
        stats.rate_pct = (stats.completions * 100)
            .checked_div(stats.total)
            .unwrap_or(0);
        env.storage().persistent().set(&stats_key, &stats);
        env.storage()
            .persistent()
            .extend_ttl(&stats_key, EVENTS_TTL_BUMP, EVENTS_TTL_BUMP);
    }

    pub fn get_student_events(env: Env, student: Address) -> Vec<LearningEvent> {
        env.storage()
            .persistent()
            .get(&DataKey::Events(student))
            .unwrap_or(Vec::new(&env))
    }

    pub fn get_course_completion_rate(env: Env, course_id: Symbol) -> CourseStats {
        env.storage()
            .persistent()
            .get(&DataKey::CourseStats(course_id))
            .unwrap_or(CourseStats {
                total: 0,
                completions: 0,
                rate_pct: 0,
            })
    }

    // ── Internal ──────────────────────────────────────────────────────────────

    /// Calls `is_locked()` on the shared contract and panics if the lock is set.
    /// No-ops if no shared contract address was registered.
    fn assert_not_locked(env: &Env) {
        let shared_addr: Option<Address> = env.storage().instance().get(&DataKey::SharedContract);
        if let Some(addr) = shared_addr {
            let locked: bool =
                env.invoke_contract(&addr, &symbol_short!("is_locked"), soroban_sdk::vec![env]);
            assert!(!locked, "contract is locked");
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    fn setup() -> (soroban_sdk::Env, AnalyticsContractClient<'static>) {
        let env = soroban_sdk::Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, AnalyticsContract);
        let client = AnalyticsContractClient::new(&env, &id);
        let admin = Address::generate(&env);
        client.initialize(&admin, &None);
        (env, client)
    }

    #[test]
    fn test_record_and_get_events() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        client.record_event(&LearningEvent {
            student: student.clone(),
            course_id: Symbol::new(&env, "course1"),
            event_type: Symbol::new(&env, "view"),
            timestamp: 1000,
            score: 0,
        });
        assert_eq!(client.get_student_events(&student).len(), 1);
    }

    #[test]
    fn test_multiple_events_accumulate() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        for i in 0..3u64 {
            client.record_event(&LearningEvent {
                student: student.clone(),
                course_id: Symbol::new(&env, "course1"),
                event_type: Symbol::new(&env, "quiz"),
                timestamp: i,
                score: 80,
            });
        }
        assert_eq!(client.get_student_events(&student).len(), 3);
    }

    #[test]
    fn test_completion_rate_no_events() {
        let (env, client) = setup();
        let stats = client.get_course_completion_rate(&Symbol::new(&env, "ghost"));
        assert_eq!(stats.total, 0);
        assert_eq!(stats.rate_pct, 0);
    }

    #[test]
    fn test_completion_rate_mixed() {
        let (env, client) = setup();
        let s1 = Address::generate(&env);
        let s2 = Address::generate(&env);
        let course = Symbol::new(&env, "blockchain");

        client.record_event(&LearningEvent {
            student: s1.clone(),
            course_id: course.clone(),
            event_type: Symbol::new(&env, "complete"),
            timestamp: 100,
            score: 90,
        });
        client.record_event(&LearningEvent {
            student: s2.clone(),
            course_id: course.clone(),
            event_type: Symbol::new(&env, "quiz"),
            timestamp: 200,
            score: 70,
        });

        let stats = client.get_course_completion_rate(&course);
        assert_eq!(stats.total, 2);
        assert_eq!(stats.completions, 1);
        assert_eq!(stats.rate_pct, 50);
    }

    #[test]
    fn test_completion_rate_all_complete() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        let course = Symbol::new(&env, "rust101");
        for t in 0..4u64 {
            client.record_event(&LearningEvent {
                student: student.clone(),
                course_id: course.clone(),
                event_type: Symbol::new(&env, "complete"),
                timestamp: t,
                score: 100,
            });
        }
        assert_eq!(client.get_course_completion_rate(&course).rate_pct, 100);
    }

    #[test]
    fn test_events_isolated_per_student() {
        let (env, client) = setup();
        let s1 = Address::generate(&env);
        let s2 = Address::generate(&env);
        client.record_event(&LearningEvent {
            student: s1.clone(),
            course_id: Symbol::new(&env, "c1"),
            event_type: Symbol::new(&env, "view"),
            timestamp: 1,
            score: 0,
        });
        assert_eq!(client.get_student_events(&s2).len(), 0);
        assert_eq!(client.get_student_events(&s1).len(), 1);
    }
}
