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

    #[test]
    fn test_upgrade_and_rollback() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, ProxyContract);
        let client = ProxyContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let impl_v1 = Address::generate(&env);
        let impl_v2 = Address::generate(&env);

        client.initialize(&admin, &impl_v1);
        assert_eq!(client.get_version(), 1);

        client.upgrade(&admin, &impl_v2);
        assert_eq!(client.get_version(), 2);
        assert_eq!(client.get_implementation(), impl_v2);

        client.rollback(&admin);
        assert_eq!(client.get_implementation(), impl_v1);
    }
}
