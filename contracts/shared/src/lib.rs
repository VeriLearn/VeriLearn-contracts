#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol, Vec};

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
        match (stored, role) {
            (Some(Role::Admin), Role::Admin) => true,
            (Some(Role::Instructor), Role::Instructor) => true,
            (Some(Role::Student), Role::Student) => true,
            _ => false,
        }
    }

    pub fn require_role(env: Env, account: Address, role: Role) {
        assert!(Self::has_role(env, account, role), "unauthorized: missing role");
    }

    pub fn validate_not_empty(value: Symbol) -> bool {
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
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn test_rbac() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, SharedContract);
        let client = SharedContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let instructor = Address::generate(&env);
        client.initialize(&admin);
        client.grant_role(&admin, &instructor, &Role::Instructor);
        assert!(client.has_role(&instructor, &Role::Instructor));
        assert!(!client.has_role(&instructor, &Role::Admin));
    }
}
