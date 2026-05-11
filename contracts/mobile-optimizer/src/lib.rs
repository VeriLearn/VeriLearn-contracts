#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Bytes, Env, Symbol};

#[contracttype]
#[derive(Clone)]
pub struct CachedContent {
    pub content_id: Symbol,
    pub data_hash: Bytes,
    pub compressed: bool,
    pub cached_at: u64,
}

#[contracttype]
pub enum DataKey {
    Cache(Symbol),
    Admin,
    GasLimit,
}

#[contract]
pub struct MobileOptimizerContract;

#[contractimpl]
impl MobileOptimizerContract {
    pub fn initialize(env: Env, admin: Address, gas_limit: u32) {
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::GasLimit, &gas_limit);
    }

    pub fn cache_content(env: Env, caller: Address, content: CachedContent) {
        caller.require_auth();
        env.storage()
            .persistent()
            .set(&DataKey::Cache(content.content_id.clone()), &content);
    }

    pub fn get_cached(env: Env, content_id: Symbol) -> Option<CachedContent> {
        env.storage()
            .persistent()
            .get(&DataKey::Cache(content_id))
    }

    pub fn invalidate_cache(env: Env, admin: Address, content_id: Symbol) {
        admin.require_auth();
        env.storage()
            .persistent()
            .remove(&DataKey::Cache(content_id));
    }

    pub fn get_gas_limit(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::GasLimit)
            .unwrap_or(1000)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn test_cache_and_retrieve() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, MobileOptimizerContract);
        let client = MobileOptimizerContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        client.initialize(&admin, &5000u32);

        let content = CachedContent {
            content_id: Symbol::new(&env, "lesson1"),
            data_hash: Bytes::from_slice(&env, &[1, 2, 3]),
            compressed: true,
            cached_at: 1000,
        };
        client.cache_content(&admin, &content);
        let cached = client.get_cached(&Symbol::new(&env, "lesson1"));
        assert!(cached.is_some());
    }
}
