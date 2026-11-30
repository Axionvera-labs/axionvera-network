use axionvera_vault_contract::{VaultContract, VaultContractClient};
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{Address, Env};

#[test]
fn vault_instance_and_balance_survive_beyond_minimum_ttl() {
    let env = Env::default();
    env.mock_all_auths();

    env.ledger().set_sequence_number(1);
    env.ledger().set_min_persistent_entry_ttl(5);
    env.ledger().set_max_entry_ttl(100);

    let contract_id = env.register(VaultContract, ());
    let client = VaultContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let deposit_token = Address::generate(&env);
    let reward_token = Address::generate(&env);
    let user = Address::generate(&env);

    client.initialize(&admin, &deposit_token, &reward_token);
    assert_eq!(client.deposit(&user, &500), 500);

    // Move well beyond the minimum persistent TTL of 5 ledgers.
    env.ledger().set_sequence_number(20);

    assert!(client.is_initialized());
    assert_eq!(client.admin(), admin);
    assert_eq!(client.user_balance(&user), 500);
    assert_eq!(client.total_deposits(), 500);
}

#[test]
fn claimable_reward_survives_beyond_minimum_ttl_until_claimed() {
    let env = Env::default();
    env.mock_all_auths();

    env.ledger().set_sequence_number(1);
    env.ledger().set_min_persistent_entry_ttl(5);
    env.ledger().set_max_entry_ttl(100);

    let contract_id = env.register(VaultContract, ());
    let client = VaultContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let deposit_token = Address::generate(&env);
    let reward_token = Address::generate(&env);
    let user = Address::generate(&env);

    client.initialize(&admin, &deposit_token, &reward_token);
    client.set_claimable_reward(&user, &250);
    assert_eq!(client.claimable_rewards(&user), 250);

    // Move beyond the minimum persistent TTL.
    env.ledger().set_sequence_number(20);

    assert_eq!(client.claimable_rewards(&user), 250);
    assert_eq!(client.claim_rewards(&user), 250);
    assert_eq!(client.claimable_rewards(&user), 0);
}

#[test]
fn active_vault_operations_refresh_ttl_for_long_running_use() {
    let env = Env::default();
    env.mock_all_auths();

    env.ledger().set_sequence_number(1);
    env.ledger().set_min_persistent_entry_ttl(5);
    env.ledger().set_max_entry_ttl(100);

    let contract_id = env.register(VaultContract, ());
    let client = VaultContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let deposit_token = Address::generate(&env);
    let reward_token = Address::generate(&env);
    let user = Address::generate(&env);

    client.initialize(&admin, &deposit_token, &reward_token);
    assert_eq!(client.deposit(&user, &300), 300);
    client.set_claimable_reward(&user, &75);

    // Move past half of the 100-ledger max TTL while entries are still alive.
    env.ledger().set_sequence_number(60);

    // Active reads and writes should refresh both instance and persistent TTLs.
    assert_eq!(client.user_balance(&user), 300);
    assert_eq!(client.claimable_rewards(&user), 75);
    assert_eq!(client.withdraw(&user, &100), 200);

    // Beyond the original lifetime from ledger 1.
    env.ledger().set_sequence_number(120);

    assert_eq!(client.user_balance(&user), 200);
    assert_eq!(client.total_deposits(), 200);
    assert_eq!(client.claim_rewards(&user), 75);
}

#[test]
fn is_initialized_refreshes_instance_ttl_for_long_running_use() {
    let env = Env::default();
    env.mock_all_auths();

    env.ledger().set_sequence_number(1);
    env.ledger().set_min_persistent_entry_ttl(5);
    env.ledger().set_max_entry_ttl(100);

    let contract_id = env.register(VaultContract, ());
    let client = VaultContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let deposit_token = Address::generate(&env);
    let reward_token = Address::generate(&env);

    client.initialize(&admin, &deposit_token, &reward_token);
    assert!(client.is_initialized());

    // Below the refresh threshold, but still alive.
    env.ledger().set_sequence_number(60);
    assert!(client.is_initialized());

    // Beyond the instance's original lifetime from ledger 1.
    env.ledger().set_sequence_number(120);
    assert!(client.is_initialized());
}
