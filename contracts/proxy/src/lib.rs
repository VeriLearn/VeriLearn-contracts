#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
pub enum DataKey {
    Implementation,
    Admin,
    Version,
    PreviousImpl,
}

#[contract]
pub struct ProxyContract;

#[contractimpl]
impl ProxyContract {
    pub fn initialize(env: Env, admin: Address, implementation: Address) {
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::Implementation, &implementation);
        env.storage().instance().set(&DataKey::Version, &1u32);
    }

    pub fn upgrade(env: Env, admin: Address, new_implementation: Address) {
        admin.require_auth();
        let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        assert!(admin == stored_admin, "unauthorized: not admin");
        let current: Address = env
            .storage()
            .instance()
            .get(&DataKey::Implementation)
            .expect("not initialized");
        env.storage()
            .instance()
            .set(&DataKey::PreviousImpl, &current);
        env.storage()
            .instance()
            .set(&DataKey::Implementation, &new_implementation);
        let version: u32 = env
            .storage()
            .instance()
            .get(&DataKey::Version)
            .unwrap_or(1);
        env.storage()
            .instance()
            .set(&DataKey::Version, &(version + 1));
    }

    pub fn rollback(env: Env, admin: Address) {
        admin.require_auth();
        let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        assert!(admin == stored_admin, "unauthorized: not admin");
        let prev: Address = env
            .storage()
            .instance()
            .get(&DataKey::PreviousImpl)
            .expect("no previous implementation");
        env.storage()
            .instance()
            .set(&DataKey::Implementation, &prev);
    }

    pub fn get_implementation(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Implementation)
            .expect("not initialized")
    }

    pub fn get_version(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::Version)
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    fn setup() -> (Env, Address, Address, ProxyContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, ProxyContract);
        let client = ProxyContractClient::new(&env, &id);
        let admin = Address::generate(&env);
        let impl_v1 = Address::generate(&env);
        client.initialize(&admin, &impl_v1);
        (env, admin, impl_v1, client)
    }

    #[test]
    fn test_upgrade_and_rollback() {
        let (env, admin, impl_v1, client) = setup();
        let impl_v2 = Address::generate(&env);

        assert_eq!(client.get_version(), 1);
        client.upgrade(&admin, &impl_v2);
        assert_eq!(client.get_version(), 2);
        assert_eq!(client.get_implementation(), impl_v2);

        client.rollback(&admin);
        assert_eq!(client.get_implementation(), impl_v1);
    }

    #[test]
    fn test_multiple_upgrades_version_increments() {
        let (env, admin, _impl_v1, client) = setup();
        for expected in 2u32..=5 {
            let new_impl = Address::generate(&env);
            client.upgrade(&admin, &new_impl);
            assert_eq!(client.get_version(), expected);
        }
    }

    #[test]
    fn test_get_implementation_after_init() {
        let (_env, _admin, impl_v1, client) = setup();
        assert_eq!(client.get_implementation(), impl_v1);
    }

    #[test]
    fn test_get_version_starts_at_one() {
        let (_env, _admin, _impl, client) = setup();
        assert_eq!(client.get_version(), 1);
    }

    #[test]
    #[should_panic(expected = "no previous implementation")]
    fn test_rollback_without_upgrade_panics() {
        let (_env, admin, _impl, client) = setup();
        client.rollback(&admin);
    }
}
