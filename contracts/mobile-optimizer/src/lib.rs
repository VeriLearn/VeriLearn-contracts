#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Bytes, Env, Symbol,
};

const CACHE_TTL_BUMP: u32 = 518400; // ~30 days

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
    SharedContract,
}

#[contract]
pub struct MobileOptimizerContract;

#[contractimpl]
impl MobileOptimizerContract {
    pub fn initialize(env: Env, admin: Address, gas_limit: u32, shared_contract: Option<Address>) {
        admin.require_auth();
        assert!(gas_limit > 0, "gas_limit must be > 0");
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::GasLimit, &gas_limit);
        if let Some(addr) = shared_contract {
            env.storage()
                .instance()
                .set(&DataKey::SharedContract, &addr);
        }
    }

    pub fn cache_content(env: Env, caller: Address, content: CachedContent) {
        caller.require_auth();
        Self::assert_not_locked(&env);
        let key = DataKey::Cache(content.content_id.clone());
        env.storage().persistent().set(&key, &content);
        env.storage()
            .persistent()
            .extend_ttl(&key, CACHE_TTL_BUMP, CACHE_TTL_BUMP);
    }

    pub fn get_cached(env: Env, content_id: Symbol) -> Option<CachedContent> {
        env.storage().persistent().get(&DataKey::Cache(content_id))
    }

    pub fn invalidate_cache(env: Env, admin: Address, content_id: Symbol) {
        admin.require_auth();
        let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        assert!(admin == stored_admin, "unauthorized: not admin");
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
        Address,
        MobileOptimizerContractClient<'static>,
    ) {
        let env = soroban_sdk::Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, MobileOptimizerContract);
        let client = MobileOptimizerContractClient::new(&env, &id);
        let admin = Address::generate(&env);
        client.initialize(&admin, &5000u32, &None);
        (env, admin, client)
    }

    fn make_content(env: &soroban_sdk::Env, id: &str, compressed: bool) -> CachedContent {
        CachedContent {
            content_id: Symbol::new(env, id),
            data_hash: Bytes::from_slice(env, &[1, 2, 3, 4]),
            compressed,
            cached_at: 1000,
        }
    }

    #[test]
    fn test_cache_and_retrieve() {
        let (env, admin, client) = setup();
        client.cache_content(&admin, &make_content(&env, "lesson1", true));
        assert!(client.get_cached(&Symbol::new(&env, "lesson1")).is_some());
    }

    #[test]
    fn test_get_cached_returns_none_for_unknown() {
        let (env, _admin, client) = setup();
        assert!(client.get_cached(&Symbol::new(&env, "missing")).is_none());
    }

    #[test]
    fn test_invalidate_removes_cache() {
        let (env, admin, client) = setup();
        client.cache_content(&admin, &make_content(&env, "lesson2", false));
        client.invalidate_cache(&admin, &Symbol::new(&env, "lesson2"));
        assert!(client.get_cached(&Symbol::new(&env, "lesson2")).is_none());
    }

    #[test]
    fn test_gas_limit_returned_correctly() {
        let (_env, _admin, client) = setup();
        assert_eq!(client.get_gas_limit(), 5000);
    }

    #[test]
    fn test_cache_overwrite() {
        let (env, admin, client) = setup();
        client.cache_content(&admin, &make_content(&env, "lesson3", false));
        client.cache_content(
            &admin,
            &CachedContent {
                content_id: Symbol::new(&env, "lesson3"),
                data_hash: Bytes::from_slice(&env, &[9, 9, 9]),
                compressed: true,
                cached_at: 9999,
            },
        );
        let cached = client.get_cached(&Symbol::new(&env, "lesson3")).unwrap();
        assert_eq!(cached.cached_at, 9999);
    }
}
