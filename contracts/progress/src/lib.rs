#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol};

const PROGRESS_TTL_BUMP: u32 = 518400; // ~30 days

#[contracttype]
#[derive(Clone)]
pub struct CourseProgress {
    pub student: Address,
    pub course_id: Symbol,
    pub completed_lessons: u32,
    pub total_lessons: u32,
    pub completed: bool,
}

#[contracttype]
pub enum DataKey {
    Progress(Address, Symbol),
    SharedContract,
}

#[contract]
pub struct ProgressContract;

#[contractimpl]
impl ProgressContract {
    pub fn initialize(env: Env, shared_contract: Option<Address>) {
        if let Some(addr) = shared_contract {
            env.storage().instance().set(&DataKey::SharedContract, &addr);
        }
    }

    pub fn enroll(env: Env, student: Address, course_id: Symbol, total_lessons: u32) {
        student.require_auth();
        Self::assert_not_locked(&env);
        assert!(total_lessons > 0, "total_lessons must be > 0");
        let key = DataKey::Progress(student.clone(), course_id.clone());
        let progress = CourseProgress {
            student,
            course_id,
            completed_lessons: 0,
            total_lessons,
            completed: false,
        };
        env.storage().persistent().set(&key, &progress);
        env.storage()
            .persistent()
            .extend_ttl(&key, PROGRESS_TTL_BUMP, PROGRESS_TTL_BUMP);
    }

    pub fn update_progress(env: Env, student: Address, course_id: Symbol, completed_lessons: u32) {
        student.require_auth();
        Self::assert_not_locked(&env);
        let key = DataKey::Progress(student.clone(), course_id.clone());
        let mut progress: CourseProgress = env
            .storage()
            .persistent()
            .get(&key)
            .expect("not enrolled");
        assert!(
            completed_lessons <= progress.total_lessons,
            "exceeds total lessons"
        );
        progress.completed_lessons = completed_lessons;
        progress.completed = completed_lessons == progress.total_lessons;
        env.storage().persistent().set(&key, &progress);
        env.storage()
            .persistent()
            .extend_ttl(&key, PROGRESS_TTL_BUMP, PROGRESS_TTL_BUMP);
    }

    pub fn get_progress(env: Env, student: Address, course_id: Symbol) -> CourseProgress {
        env.storage()
            .persistent()
            .get(&DataKey::Progress(student, course_id))
            .expect("not enrolled")
    }

    pub fn is_completed(env: Env, student: Address, course_id: Symbol) -> bool {
        env.storage()
            .persistent()
            .get::<DataKey, CourseProgress>(&DataKey::Progress(student, course_id))
            .map(|p| p.completed)
            .unwrap_or(false)
    }

    fn assert_not_locked(env: &Env) {
        let shared_addr: Option<Address> = env
            .storage()
            .instance()
            .get(&DataKey::SharedContract);
        if let Some(addr) = shared_addr {
            let locked: bool = env.invoke_contract(
                &addr,
                &symbol_short!("is_locked"),
                soroban_sdk::vec![env],
            );
            assert!(!locked, "contract is locked");
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    fn setup() -> (soroban_sdk::Env, ProgressContractClient<'static>) {
        let env = soroban_sdk::Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, ProgressContract);
        let client = ProgressContractClient::new(&env, &id);
        client.initialize(&None);
        (env, client)
    }

    #[test]
    fn test_enroll_and_complete() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        let course = Symbol::new(&env, "rust101");
        client.enroll(&student, &course, &5u32);
        client.update_progress(&student, &course, &5u32);
        assert!(client.is_completed(&student, &course));
    }

    #[test]
    fn test_partial_progress_not_completed() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        let course = Symbol::new(&env, "wasm");
        client.enroll(&student, &course, &10u32);
        client.update_progress(&student, &course, &7u32);
        assert!(!client.is_completed(&student, &course));
        assert_eq!(client.get_progress(&student, &course).completed_lessons, 7);
    }

    #[test]
    fn test_is_completed_returns_false_for_unknown() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        assert!(!client.is_completed(&student, &Symbol::new(&env, "ghost")));
    }

    #[test]
    #[should_panic(expected = "exceeds total lessons")]
    fn test_update_exceeds_total_panics() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        let course = Symbol::new(&env, "c1");
        client.enroll(&student, &course, &5u32);
        client.update_progress(&student, &course, &6u32);
    }

    #[test]
    #[should_panic(expected = "not enrolled")]
    fn test_update_without_enroll_panics() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        client.update_progress(&student, &Symbol::new(&env, "c1"), &1u32);
    }

    #[test]
    fn test_progress_isolated_per_student() {
        let (env, client) = setup();
        let s1 = Address::generate(&env);
        let s2 = Address::generate(&env);
        let course = Symbol::new(&env, "shared_course");
        client.enroll(&s1, &course, &4u32);
        client.enroll(&s2, &course, &4u32);
        client.update_progress(&s1, &course, &4u32);
        assert!(client.is_completed(&s1, &course));
        assert!(!client.is_completed(&s2, &course));
    }
}
