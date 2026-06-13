#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env};

const BALANCE_TTL_BUMP: u32 = 518400; // ~30 days

#[contracttype]
pub enum DataKey {
    Balance(Address),
    Staked(Address),
    Admin,
    TotalSupply,
    SharedContract,
}

#[contract]
pub struct TokenContract;

#[contractimpl]
impl TokenContract {
    pub fn initialize(
        env: Env,
        admin: Address,
        initial_supply: i128,
        shared_contract: Option<Address>,
    ) {
        admin.require_auth();
        assert!(initial_supply >= 0, "initial supply must be non-negative");
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::TotalSupply, &initial_supply);
        let key = DataKey::Balance(admin.clone());
        env.storage().persistent().set(&key, &initial_supply);
        env.storage()
            .persistent()
            .extend_ttl(&key, BALANCE_TTL_BUMP, BALANCE_TTL_BUMP);
        if let Some(addr) = shared_contract {
            env.storage().instance().set(&DataKey::SharedContract, &addr);
        }
    }

    pub fn balance(env: Env, account: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(account))
            .unwrap_or(0)
    }

    pub fn staked_balance(env: Env, account: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Staked(account))
            .unwrap_or(0)
    }

    pub fn total_supply(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::TotalSupply)
            .unwrap_or(0)
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        Self::assert_not_locked(&env);
        assert!(amount > 0, "amount must be positive");
        let from_bal = Self::balance(env.clone(), from.clone());
        assert!(from_bal >= amount, "insufficient balance");
        let from_key = DataKey::Balance(from.clone());
        let to_key = DataKey::Balance(to.clone());
        env.storage()
            .persistent()
            .set(&from_key, &(from_bal - amount));
        env.storage()
            .persistent()
            .extend_ttl(&from_key, BALANCE_TTL_BUMP, BALANCE_TTL_BUMP);
        let to_bal = Self::balance(env.clone(), to.clone());
        env.storage()
            .persistent()
            .set(&to_key, &(to_bal + amount));
        env.storage()
            .persistent()
            .extend_ttl(&to_key, BALANCE_TTL_BUMP, BALANCE_TTL_BUMP);
    }

    pub fn stake(env: Env, account: Address, amount: i128) {
        account.require_auth();
        Self::assert_not_locked(&env);
        assert!(amount > 0, "amount must be positive");
        let bal = Self::balance(env.clone(), account.clone());
        assert!(bal >= amount, "insufficient balance");
        let bal_key = DataKey::Balance(account.clone());
        let stk_key = DataKey::Staked(account.clone());
        let staked = Self::staked_balance(env.clone(), account.clone());
        env.storage()
            .persistent()
            .set(&bal_key, &(bal - amount));
        env.storage()
            .persistent()
            .extend_ttl(&bal_key, BALANCE_TTL_BUMP, BALANCE_TTL_BUMP);
        env.storage()
            .persistent()
            .set(&stk_key, &(staked + amount));
        env.storage()
            .persistent()
            .extend_ttl(&stk_key, BALANCE_TTL_BUMP, BALANCE_TTL_BUMP);
    }

    pub fn unstake(env: Env, account: Address, amount: i128) {
        account.require_auth();
        Self::assert_not_locked(&env);
        assert!(amount > 0, "amount must be positive");
        let staked = Self::staked_balance(env.clone(), account.clone());
        assert!(staked >= amount, "insufficient staked balance");
        let stk_key = DataKey::Staked(account.clone());
        let bal_key = DataKey::Balance(account.clone());
        env.storage()
            .persistent()
            .set(&stk_key, &(staked - amount));
        env.storage()
            .persistent()
            .extend_ttl(&stk_key, BALANCE_TTL_BUMP, BALANCE_TTL_BUMP);
        let bal = Self::balance(env.clone(), account.clone());
        env.storage()
            .persistent()
            .set(&bal_key, &(bal + amount));
        env.storage()
            .persistent()
            .extend_ttl(&bal_key, BALANCE_TTL_BUMP, BALANCE_TTL_BUMP);
    }

    pub fn reward(env: Env, to: Address, amount: i128) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        Self::assert_not_locked(&env);
        assert!(amount > 0, "reward must be positive");
        let bal = Self::balance(env.clone(), to.clone());
        let key = DataKey::Balance(to.clone());
        env.storage().persistent().set(&key, &(bal + amount));
        env.storage()
            .persistent()
            .extend_ttl(&key, BALANCE_TTL_BUMP, BALANCE_TTL_BUMP);
        let supply: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalSupply)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::TotalSupply, &(supply + amount));
    }

    fn assert_not_locked(env: &Env) {
        let shared_addr: Option<Address> = env
            .storage()
            .instance()
            .get(&DataKey::SharedContract);
        if let Some(addr) = shared_addr {
            let locked: bool = env.invoke_contract(
                &addr,
                &symbol_short!("is_locked"),
                soroban_sdk::vec![env],
            );
            assert!(!locked, "contract is locked");
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    fn setup() -> (Env, Address, TokenContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, TokenContract);
        let client = TokenContractClient::new(&env, &id);
        let admin = Address::generate(&env);
        client.initialize(&admin, &1_000_000, &None);
        (env, admin, client)
    }

    #[test]
    fn test_transfer_and_stake() {
        let (env, admin, client) = setup();
        let user = Address::generate(&env);
        client.transfer(&admin, &user, &500);
        assert_eq!(client.balance(&user), 500);
        client.stake(&user, &200);
        assert_eq!(client.balance(&user), 300);
        assert_eq!(client.staked_balance(&user), 200);
    }

    #[test]
    fn test_unstake_returns_balance() {
        let (env, admin, client) = setup();
        let user = Address::generate(&env);
        client.transfer(&admin, &user, &1000);
        client.stake(&user, &400);
        client.unstake(&user, &150);
        assert_eq!(client.staked_balance(&user), 250);
        assert_eq!(client.balance(&user), 750);
    }

    #[test]
    fn test_reward_increases_supply() {
        let (env, admin, client) = setup();
        let student = Address::generate(&env);
        let before = client.total_supply();
        client.reward(&admin, &student, &200);
        assert_eq!(client.total_supply(), before + 200);
    }

    #[test]
    #[should_panic(expected = "insufficient balance")]
    fn test_transfer_overdraft_panics() {
        let (env, admin, client) = setup();
        let user = Address::generate(&env);
        client.transfer(&admin, &user, &100);
        client.transfer(&user, &admin, &9999);
    }

    #[test]
    #[should_panic(expected = "insufficient staked balance")]
    fn test_unstake_overdraft_panics() {
        let (env, admin, client) = setup();
        let user = Address::generate(&env);
        client.transfer(&admin, &user, &100);
        client.unstake(&user, &50);
    }

    #[test]
    fn test_transfer_preserves_total_supply() {
        let (env, admin, client) = setup();
        let user = Address::generate(&env);
        let supply = client.total_supply();
        client.transfer(&admin, &user, &300);
        assert_eq!(client.balance(&admin) + client.balance(&user), supply);
    }

    #[test]
    fn test_stake_unstake_roundtrip() {
        let (env, admin, client) = setup();
        let user = Address::generate(&env);
        client.transfer(&admin, &user, &500);
        let before = client.balance(&user);
        client.stake(&user, &500);
        client.unstake(&user, &500);
        assert_eq!(client.balance(&user), before);
        assert_eq!(client.staked_balance(&user), 0);
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    #[test]
    fn prop_transfer_preserves_sum() {
        for amount in [1i128, 50, 100, 999, 10_000] {
            let env = Env::default();
            env.mock_all_auths();
            let id = env.register_contract(None, TokenContract);
            let client = TokenContractClient::new(&env, &id);
            let admin = Address::generate(&env);
            let user = Address::generate(&env);
            client.initialize(&admin, &1_000_000, &None);
            client.transfer(&admin, &user, &amount);
            assert_eq!(
                client.balance(&admin) + client.balance(&user),
                1_000_000,
                "sum broken for amount={amount}"
            );
        }
    }

    #[test]
    fn prop_stake_unstake_identity() {
        for amount in [1i128, 10, 250, 1000] {
            let env = Env::default();
            env.mock_all_auths();
            let id = env.register_contract(None, TokenContract);
            let client = TokenContractClient::new(&env, &id);
            let admin = Address::generate(&env);
            let user = Address::generate(&env);
            client.initialize(&admin, &1_000_000, &None);
            client.transfer(&admin, &user, &amount);
            let before = client.balance(&user);
            client.stake(&user, &amount);
            client.unstake(&user, &amount);
            assert_eq!(client.balance(&user), before);
        }
    }

    #[test]
    fn prop_reward_increases_supply_exactly() {
        for amount in [1i128, 100, 5_000, 1_000_000] {
            let env = Env::default();
            env.mock_all_auths();
            let id = env.register_contract(None, TokenContract);
            let client = TokenContractClient::new(&env, &id);
            let admin = Address::generate(&env);
            let student = Address::generate(&env);
            client.initialize(&admin, &0, &None);
            let before = client.total_supply();
            client.reward(&admin, &student, &amount);
            assert_eq!(client.total_supply(), before + amount);
        }
    }

    #[test]
    fn prop_balance_plus_staked_equals_original() {
        for amount in [50i128, 200, 1000] {
            let env = Env::default();
            env.mock_all_auths();
            let id = env.register_contract(None, TokenContract);
            let client = TokenContractClient::new(&env, &id);
            let admin = Address::generate(&env);
            let user = Address::generate(&env);
            client.initialize(&admin, &1_000_000, &None);
            client.transfer(&admin, &user, &amount);
            let original = client.balance(&user);
            for stake_amt in [10i128, 20, 30].iter().copied().filter(|&s| s <= amount) {
                client.stake(&user, &stake_amt);
                assert_eq!(client.balance(&user) + client.staked_balance(&user), original);
                client.unstake(&user, &stake_amt);
            }
        }
    }
}
