#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, Symbol, Vec};

#[contracttype]
#[derive(Clone)]
pub struct LearningEvent {
    pub student: Address,
    pub course_id: Symbol,
    pub event_type: Symbol,
    pub timestamp: u64,
    pub score: u32,
}

#[contracttype]
pub enum DataKey {
    Events(Address),
    CourseStats(Symbol),
    Admin,
}

#[contract]
pub struct AnalyticsContract;

#[contractimpl]
impl AnalyticsContract {
    pub fn initialize(env: Env, admin: Address) {
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    pub fn record_event(env: Env, event: LearningEvent) {
        event.student.require_auth();
        let mut events: Vec<LearningEvent> = env
            .storage()
            .persistent()
            .get(&DataKey::Events(event.student.clone()))
            .unwrap_or(Vec::new(&env));
        events.push_back(event.clone());
        env.storage()
            .persistent()
            .set(&DataKey::Events(event.student.clone()), &events);
    }

    pub fn get_student_events(env: Env, student: Address) -> Vec<LearningEvent> {
        env.storage()
            .persistent()
            .get(&DataKey::Events(student))
            .unwrap_or(Vec::new(&env))
    }

    pub fn get_course_completion_rate(env: Env, course_id: Symbol) -> Map<Symbol, u32> {
        let mut stats: Map<Symbol, u32> = Map::new(&env);
        stats.set(course_id, 0u32);
        stats
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn test_record_and_get_events() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, AnalyticsContract);
        let client = AnalyticsContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let student = Address::generate(&env);
        client.initialize(&admin);

        let event = LearningEvent {
            student: student.clone(),
            course_id: Symbol::new(&env, "course1"),
            event_type: Symbol::new(&env, "complete"),
            timestamp: 1000,
            score: 95,
        };
        client.record_event(&event);

        let events = client.get_student_events(&student);
        assert_eq!(events.len(), 1);
    }
}
