#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol};

const SEARCH_TTL_BUMP: u32 = 518400; // ~30 days

#[contracttype]
#[derive(Clone)]
pub struct SearchResult {
    pub id: Symbol,
    pub title: Symbol,
    pub relevance: u32,
}

#[contracttype]
pub enum DataKey {
    SavedSearch(Address, Symbol),
    Index(Symbol),
    SearchCount(Address),
    Admin,
    SharedContract,
}

#[contract]
pub struct SearchContract;

#[contractimpl]
impl SearchContract {
    pub fn initialize(env: Env, admin: Address, shared_contract: Option<Address>) {
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        if let Some(addr) = shared_contract {
            env.storage()
                .instance()
                .set(&DataKey::SharedContract, &addr);
        }
    }

    pub fn index_content(env: Env, admin: Address, content_id: Symbol, title: Symbol) {
        admin.require_auth();
        let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        assert!(admin == stored_admin, "unauthorized: not admin");
        let result = SearchResult {
            id: content_id.clone(),
            title,
            relevance: 100,
        };
        let key = DataKey::Index(content_id);
        env.storage().persistent().set(&key, &result);
        env.storage()
            .persistent()
            .extend_ttl(&key, SEARCH_TTL_BUMP, SEARCH_TTL_BUMP);
    }

    pub fn search(env: Env, query: Symbol) -> Option<SearchResult> {
        env.storage().persistent().get(&DataKey::Index(query))
    }

    pub fn save_search(env: Env, user: Address, name: Symbol, query: Symbol) {
        user.require_auth();
        Self::assert_not_locked(&env);
        let skey = DataKey::SavedSearch(user.clone(), name);
        env.storage().persistent().set(&skey, &query);
        env.storage()
            .persistent()
            .extend_ttl(&skey, SEARCH_TTL_BUMP, SEARCH_TTL_BUMP);
        let ckey = DataKey::SearchCount(user.clone());
        let count: u32 = env.storage().persistent().get(&ckey).unwrap_or(0);
        env.storage().persistent().set(&ckey, &(count + 1));
        env.storage()
            .persistent()
            .extend_ttl(&ckey, SEARCH_TTL_BUMP, SEARCH_TTL_BUMP);
    }

    pub fn get_saved_search(env: Env, user: Address, name: Symbol) -> Option<Symbol> {
        env.storage()
            .persistent()
            .get(&DataKey::SavedSearch(user, name))
    }

    pub fn get_search_count(env: Env, user: Address) -> u32 {
        env.storage()
            .persistent()
            .get(&DataKey::SearchCount(user))
            .unwrap_or(0)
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

    fn setup() -> (soroban_sdk::Env, Address, SearchContractClient<'static>) {
        let env = soroban_sdk::Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, SearchContract);
        let client = SearchContractClient::new(&env, &id);
        let admin = Address::generate(&env);
        client.initialize(&admin, &None);
        (env, admin, client)
    }

    #[test]
    fn test_index_and_search() {
        let (env, admin, client) = setup();
        client.index_content(
            &admin,
            &Symbol::new(&env, "course1"),
            &Symbol::new(&env, "Rust101"),
        );
        let result = client.search(&Symbol::new(&env, "course1"));
        assert!(result.is_some());
        assert_eq!(result.unwrap().relevance, 100);
    }

    #[test]
    #[should_panic(expected = "unauthorized: not admin")]
    fn test_index_content_rejects_non_admin() {
        let (env, _admin, client) = setup();
        let stranger = Address::generate(&env);
        client.index_content(
            &stranger,
            &Symbol::new(&env, "course1"),
            &Symbol::new(&env, "Rust101"),
        );
    }

    #[test]
    fn test_search_returns_none_for_unknown() {
        let (env, _admin, client) = setup();
        assert!(client.search(&Symbol::new(&env, "missing")).is_none());
    }

    #[test]
    fn test_save_and_get_saved_search() {
        let (env, _admin, client) = setup();
        let user = Address::generate(&env);
        client.save_search(
            &user,
            &Symbol::new(&env, "s1"),
            &Symbol::new(&env, "blockchain"),
        );
        assert_eq!(
            client
                .get_saved_search(&user, &Symbol::new(&env, "s1"))
                .unwrap(),
            Symbol::new(&env, "blockchain")
        );
    }

    #[test]
    fn test_search_count_increments() {
        let (env, _admin, client) = setup();
        let user = Address::generate(&env);
        for name in ["s0", "s1", "s2"] {
            client.save_search(&user, &Symbol::new(&env, name), &Symbol::new(&env, "q"));
        }
        assert_eq!(client.get_search_count(&user), 3);
    }

    #[test]
    fn test_search_counts_isolated_per_user() {
        let (env, _admin, client) = setup();
        let u1 = Address::generate(&env);
        let u2 = Address::generate(&env);
        client.save_search(&u1, &Symbol::new(&env, "a"), &Symbol::new(&env, "q"));
        client.save_search(&u1, &Symbol::new(&env, "b"), &Symbol::new(&env, "q"));
        assert_eq!(client.get_search_count(&u1), 2);
        assert_eq!(client.get_search_count(&u2), 0);
    }
}
