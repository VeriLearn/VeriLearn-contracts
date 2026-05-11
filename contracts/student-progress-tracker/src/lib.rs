#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, Symbol, Vec};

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
}

#[contract]
pub struct StudentProgressTrackerContract;

#[contractimpl]
impl StudentProgressTrackerContract {
    pub fn record_module(
        env: Env,
        student: Address,
        course_id: Symbol,
        module: ModuleProgress,
    ) {
        student.require_auth();
        let mut modules: Map<Symbol, ModuleProgress> = env
            .storage()
            .persistent()
            .get(&DataKey::Modules(student.clone(), course_id.clone()))
            .unwrap_or(Map::new(&env));
        modules.set(module.module_id.clone(), module);
        env.storage()
            .persistent()
            .set(&DataKey::Modules(student.clone(), course_id.clone()), &modules);

        let mut courses: Vec<Symbol> = env
            .storage()
            .persistent()
            .get(&DataKey::CourseList(student.clone()))
            .unwrap_or(Vec::new(&env));
        if !courses.contains(&course_id) {
            courses.push_back(course_id.clone());
            env.storage()
                .persistent()
                .set(&DataKey::CourseList(student), &courses);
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
        let completed = modules
            .values()
            .iter()
            .filter(|m| m.completed)
            .count() as u32;
        (completed * 100) / total
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn test_module_tracking() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id =
            env.register_contract(None, StudentProgressTrackerContract);
        let client = StudentProgressTrackerContractClient::new(&env, &contract_id);

        let student = Address::generate(&env);
        let course = Symbol::new(&env, "blockchain101");
        let module = ModuleProgress {
            module_id: Symbol::new(&env, "mod1"),
            score: 90,
            attempts: 1,
            completed: true,
            completed_at: 2000,
        };
        client.record_module(&student, &course, &module);
        assert_eq!(client.completion_percentage(&student, &course), 100);
    }
}
