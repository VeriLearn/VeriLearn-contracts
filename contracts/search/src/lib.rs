#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol, Vec};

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
}

#[contract]
pub struct SearchContract;

#[contractimpl]
impl SearchContract {
    pub fn index_content(env: Env, admin: Address, content_id: Symbol, title: Symbol) {
        admin.require_auth();
        let result = SearchResult {
            id: content_id.clone(),
            title,
            relevance: 100,
        };
        env.storage()
            .persistent()
            .set(&DataKey::Index(content_id), &result);
    }

    pub fn search(env: Env, query: Symbol) -> Option<SearchResult> {
        env.storage().persistent().get(&DataKey::Index(query))
    }

    pub fn save_search(env: Env, user: Address, name: Symbol, query: Symbol) {
        user.require_auth();
        env.storage()
            .persistent()
            .set(&DataKey::SavedSearch(user.clone(), name), &query);
        let count: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::SearchCount(user.clone()))
            .unwrap_or(0);
        env.storage()
            .persistent()
            .set(&DataKey::SearchCount(user), &(count + 1));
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
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn test_index_and_search() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, SearchContract);
        let client = SearchContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        client.index_content(
            &admin,
            &Symbol::new(&env, "course1"),
            &Symbol::new(&env, "Rust101"),
        );
        let result = client.search(&Symbol::new(&env, "course1"));
        assert!(result.is_some());

        client.save_search(&user, &Symbol::new(&env, "fav"), &Symbol::new(&env, "course1"));
        assert_eq!(client.get_search_count(&user), 1);
    }
}
