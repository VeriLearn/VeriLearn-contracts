#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol};

#[contracttype]
pub enum Role {
    Admin,
    Instructor,
    Student,
}

#[contracttype]
pub enum DataKey {
    Role(Address),
    Locked,
}

#[contract]
pub struct SharedContract;

#[contractimpl]
impl SharedContract {
    pub fn initialize(env: Env, admin: Address) {
        admin.require_auth();
        env.storage()
            .instance()
            .set(&DataKey::Role(admin), &Role::Admin);
        env.storage().instance().set(&DataKey::Locked, &false);
    }

    pub fn grant_role(env: Env, admin: Address, account: Address, role: Role) {
        admin.require_auth();
        Self::require_role(env.clone(), admin, Role::Admin);
        env.storage()
            .instance()
            .set(&DataKey::Role(account), &role);
    }

    pub fn has_role(env: Env, account: Address, role: Role) -> bool {
        let stored: Option<Role> = env.storage().instance().get(&DataKey::Role(account));
        matches!(
            (stored, role),
            (Some(Role::Admin), Role::Admin)
                | (Some(Role::Instructor), Role::Instructor)
                | (Some(Role::Student), Role::Student)
        )
    }

    pub fn require_role(env: Env, account: Address, role: Role) {
        assert!(
            Self::has_role(env, account, role),
            "unauthorized: missing role"
        );
    }

    /// Returns `true` if `value` is not the void/empty symbol.
    pub fn validate_not_empty(_env: Env, value: Symbol) -> bool {
        !value.is_void()
    }

    pub fn set_locked(env: Env, admin: Address, locked: bool) {
        admin.require_auth();
        Self::require_role(env.clone(), admin, Role::Admin);
        env.storage().instance().set(&DataKey::Locked, &locked);
    }

    pub fn is_locked(env: Env) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Locked)
            .unwrap_or(false)
    }

    /// Panics with "contract is locked" when the global lock is set.
    /// Call at the top of any function that should be pauseable.
    pub fn check_not_locked(env: Env) {
        assert!(!Self::is_locked(env), "contract is locked");
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    fn setup() -> (soroban_sdk::Env, Address, SharedContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, SharedContract);
        let client = SharedContractClient::new(&env, &id);
        let admin = Address::generate(&env);
        client.initialize(&admin);
        (env, admin, client)
    }

    #[test]
    fn test_rbac_grant_and_check() {
        let (env, admin, client) = setup();
        let instructor = Address::generate(&env);
        client.grant_role(&admin, &instructor, &Role::Instructor);
        assert!(client.has_role(&instructor, &Role::Instructor));
        assert!(!client.has_role(&instructor, &Role::Admin));
    }

    #[test]
    fn test_grant_student_role() {
        let (env, admin, client) = setup();
        let student = Address::generate(&env);
        client.grant_role(&admin, &student, &Role::Student);
        assert!(client.has_role(&student, &Role::Student));
        assert!(!client.has_role(&student, &Role::Instructor));
    }

    #[test]
    fn test_admin_has_admin_role() {
        let (env, admin, client) = setup();
        assert!(client.has_role(&admin, &Role::Admin));
    }

    #[test]
    fn test_lock_and_unlock() {
        let (env, admin, client) = setup();
        assert!(!client.is_locked());
        client.set_locked(&admin, &true);
        assert!(client.is_locked());
        client.set_locked(&admin, &false);
        assert!(!client.is_locked());
    }

    #[test]
    fn test_check_not_locked_passes_when_unlocked() {
        let (_env, _admin, client) = setup();
        // Should not panic
        client.check_not_locked();
    }

    #[test]
    #[should_panic(expected = "contract is locked")]
    fn test_check_not_locked_panics_when_locked() {
        let (env, admin, client) = setup();
        client.set_locked(&admin, &true);
        client.check_not_locked();
    }

    #[test]
    fn test_unknown_address_has_no_role() {
        let (env, _admin, client) = setup();
        let stranger = Address::generate(&env);
        assert!(!client.has_role(&stranger, &Role::Admin));
        assert!(!client.has_role(&stranger, &Role::Student));
    }
}
