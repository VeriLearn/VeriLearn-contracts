#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, Map, Symbol, Vec,
};

const MODULE_TTL_BUMP: u32 = 518400; // ~30 days

#[contracttype]
#[derive(Clone)]
pub struct ModuleProgress {
    pub module_id: Symbol,
    pub score: u32,
    pub attempts: u32,
    pub completed: bool,
    pub completed_at: u64,
}

#[contracttype]
pub enum DataKey {
    Modules(Address, Symbol),
    CourseList(Address),
    SharedContract,
}

#[contract]
pub struct StudentProgressTrackerContract;

#[contractimpl]
impl StudentProgressTrackerContract {
    pub fn initialize(env: Env, shared_contract: Option<Address>) {
        if let Some(addr) = shared_contract {
            env.storage()
                .instance()
                .set(&DataKey::SharedContract, &addr);
        }
    }

    pub fn record_module(env: Env, student: Address, course_id: Symbol, module: ModuleProgress) {
        student.require_auth();
        Self::assert_not_locked(&env);
        assert!(module.score <= 100, "score must be 0-100");
        let mkey = DataKey::Modules(student.clone(), course_id.clone());
        let mut modules: Map<Symbol, ModuleProgress> = env
            .storage()
            .persistent()
            .get(&mkey)
            .unwrap_or(Map::new(&env));
        modules.set(module.module_id.clone(), module);
        env.storage().persistent().set(&mkey, &modules);
        env.storage()
            .persistent()
            .extend_ttl(&mkey, MODULE_TTL_BUMP, MODULE_TTL_BUMP);

        let ckey = DataKey::CourseList(student.clone());
        let mut courses: Vec<Symbol> = env
            .storage()
            .persistent()
            .get(&ckey)
            .unwrap_or(Vec::new(&env));
        if !courses.contains(&course_id) {
            courses.push_back(course_id.clone());
            env.storage().persistent().set(&ckey, &courses);
            env.storage()
                .persistent()
                .extend_ttl(&ckey, MODULE_TTL_BUMP, MODULE_TTL_BUMP);
        }
    }

    pub fn get_module(
        env: Env,
        student: Address,
        course_id: Symbol,
        module_id: Symbol,
    ) -> Option<ModuleProgress> {
        let modules: Map<Symbol, ModuleProgress> = env
            .storage()
            .persistent()
            .get(&DataKey::Modules(student, course_id))
            .unwrap_or(Map::new(&env));
        modules.get(module_id)
    }

    pub fn get_course_progress(
        env: Env,
        student: Address,
        course_id: Symbol,
    ) -> Map<Symbol, ModuleProgress> {
        env.storage()
            .persistent()
            .get(&DataKey::Modules(student, course_id))
            .unwrap_or(Map::new(&env))
    }

    pub fn completion_percentage(env: Env, student: Address, course_id: Symbol) -> u32 {
        let modules: Map<Symbol, ModuleProgress> = env
            .storage()
            .persistent()
            .get(&DataKey::Modules(student, course_id))
            .unwrap_or(Map::new(&env));
        if modules.is_empty() {
            return 0;
        }
        let total = modules.len();
        let completed = modules.values().iter().filter(|m| m.completed).count() as u32;
        (completed * 100) / total
    }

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

    fn setup() -> (
        soroban_sdk::Env,
        StudentProgressTrackerContractClient<'static>,
    ) {
        let env = soroban_sdk::Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, StudentProgressTrackerContract);
        let client = StudentProgressTrackerContractClient::new(&env, &id);
        client.initialize(&None);
        (env, client)
    }

    fn make_module(
        env: &soroban_sdk::Env,
        id: &str,
        score: u32,
        completed: bool,
    ) -> ModuleProgress {
        ModuleProgress {
            module_id: Symbol::new(env, id),
            score,
            attempts: 1,
            completed,
            completed_at: 1000,
        }
    }

    #[test]
    fn test_module_tracking_complete() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        let course = Symbol::new(&env, "blockchain101");
        client.record_module(&student, &course, &make_module(&env, "mod1", 90, true));
        assert_eq!(client.completion_percentage(&student, &course), 100);
    }

    #[test]
    fn test_completion_percentage_mixed() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        let course = Symbol::new(&env, "c1");
        for (id, score, done) in [
            ("m1", 100, true),
            ("m2", 60, false),
            ("m3", 80, true),
            ("m4", 40, false),
        ] {
            client.record_module(&student, &course, &make_module(&env, id, score, done));
        }
        assert_eq!(client.completion_percentage(&student, &course), 50);
    }

    #[test]
    fn test_get_module_returns_correct_data() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        let course = Symbol::new(&env, "c1");
        client.record_module(&student, &course, &make_module(&env, "m1", 75, true));
        let m = client
            .get_module(&student, &course, &Symbol::new(&env, "m1"))
            .unwrap();
        assert_eq!(m.score, 75);
        assert!(m.completed);
    }

    #[test]
    fn test_get_module_returns_none_for_unknown() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        let course = Symbol::new(&env, "c1");
        assert!(client
            .get_module(&student, &course, &Symbol::new(&env, "ghost"))
            .is_none());
    }

    #[test]
    fn test_upsert_module_updates_score() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        let course = Symbol::new(&env, "c1");
        client.record_module(&student, &course, &make_module(&env, "m1", 50, false));
        client.record_module(
            &student,
            &course,
            &ModuleProgress {
                module_id: Symbol::new(&env, "m1"),
                score: 95,
                attempts: 2,
                completed: true,
                completed_at: 2000,
            },
        );
        let m = client
            .get_module(&student, &course, &Symbol::new(&env, "m1"))
            .unwrap();
        assert_eq!(m.score, 95);
        assert_eq!(m.attempts, 2);
    }

    #[test]
    fn test_no_modules_zero_pct() {
        let (env, client) = setup();
        let student = Address::generate(&env);
        assert_eq!(
            client.completion_percentage(&student, &Symbol::new(&env, "empty")),
            0
        );
    }
}
