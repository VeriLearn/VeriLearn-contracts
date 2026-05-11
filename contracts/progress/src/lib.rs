#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol};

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
}

#[contract]
pub struct ProgressContract;

#[contractimpl]
impl ProgressContract {
    pub fn enroll(env: Env, student: Address, course_id: Symbol, total_lessons: u32) {
        student.require_auth();
        let progress = CourseProgress {
            student: student.clone(),
            course_id: course_id.clone(),
            completed_lessons: 0,
            total_lessons,
            completed: false,
        };
        env.storage()
            .persistent()
            .set(&DataKey::Progress(student, course_id), &progress);
    }

    pub fn update_progress(env: Env, student: Address, course_id: Symbol, completed_lessons: u32) {
        student.require_auth();
        let mut progress: CourseProgress = env
            .storage()
            .persistent()
            .get(&DataKey::Progress(student.clone(), course_id.clone()))
            .expect("not enrolled");
        assert!(
            completed_lessons <= progress.total_lessons,
            "exceeds total lessons"
        );
        progress.completed_lessons = completed_lessons;
        progress.completed = completed_lessons == progress.total_lessons;
        env.storage()
            .persistent()
            .set(&DataKey::Progress(student, course_id), &progress);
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
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn test_enroll_and_complete() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, ProgressContract);
        let client = ProgressContractClient::new(&env, &contract_id);

        let student = Address::generate(&env);
        let course = Symbol::new(&env, "rust101");
        client.enroll(&student, &course, &5u32);
        client.update_progress(&student, &course, &5u32);
        assert!(client.is_completed(&student, &course));
    }
}
