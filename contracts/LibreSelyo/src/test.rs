#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, token, Address, Env};

// Helper to scale integer values to Soroban's native 7 decimals (1 token = 10,000,000 units)
fn native_amount(amount: i128) -> i128 {
    amount * 10_000_000
}

fn setup_test_token(env: &Env, admin: &Address) -> (token::Client<'static>, token::StellarAssetClient<'static>) {
    let contract_id = env.register_stellar_asset_contract(admin.clone());
    let token_client = token::Client::new(env, &contract_id);
    let asset_client = token::StellarAssetClient::new(env, &contract_id);
    (token_client, asset_client)
}

#[test]
fn test_happy_path_book_exchange() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, LibreSelyoContract);
    let client = LibreSelyoContractClient::new(&env, &contract_id);

    let token_admin = Address::generate(&env);
    let (mock_token, token_admin_client) = setup_test_token(&env, &token_admin);

    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);

    // Properly scale minting to match 7 decimals
    token_admin_client.mint(&buyer, &native_amount(2000));

    // Test 1: Full Book Sale Escrow Happy Path
    let sale_price = native_amount(1200);
    client.list_book_sale(&101, &seller, &buyer, &mock_token.address, &sale_price);
    client.deposit_payment(&101);
    client.confirm_delivery(&101);

    assert_eq!(mock_token.balance(&seller), native_amount(1200));
    assert_eq!(mock_token.balance(&buyer), native_amount(800));
}

#[test]
#[should_panic(expected = "Sale listing identity already exists")]
fn test_edge_case_duplicate_listing() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, LibreSelyoContract);
    let client = LibreSelyoContractClient::new(&env, &contract_id);

    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);
    let token_addr = Address::generate(&env);

    client.list_book_sale(&1, &seller, &buyer, &token_addr, &native_amount(500));
    // Test 2: Crash when making an identical sale identifier 
    client.list_book_sale(&1, &seller, &buyer, &token_addr, &native_amount(500));
}

#[test]
fn test_state_verification() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, LibreSelyoContract);
    let client = LibreSelyoContractClient::new(&env, &contract_id);

    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);
    let token_addr = Address::generate(&env);

    let sale_price = native_amount(850);
    client.list_book_sale(&55, &seller, &buyer, &token_addr, &sale_price);
    
    // Test 3: Validate persistent on-chain state updates cleanly
    let state = client.get_sale(&55);
    assert_eq!(state.price, sale_price);
    assert_eq!(state.is_funded, false);
}

#[test]
#[should_panic(expected = "Cannot complete unfunded escrow")]
fn test_edge_case_delivery_without_funds() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, LibreSelyoContract);
    let client = LibreSelyoContractClient::new(&env, &contract_id);

    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);
    let token_addr = Address::generate(&env);

    client.list_book_sale(&2, &seller, &buyer, &token_addr, &native_amount(1000));
    // Test 4: Cannot claim an empty/unfunded escrow balance
    client.confirm_delivery(&2);
}

#[test]
#[should_panic(expected = "Payment already deposited")]
fn test_edge_case_double_deposit() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, LibreSelyoContract);
    let client = LibreSelyoContractClient::new(&env, &contract_id);

    let token_admin = Address::generate(&env);
    let (mock_token, token_admin_client) = setup_test_token(&env, &token_admin);
    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);

    token_admin_client.mint(&buyer, &native_amount(3000));

    client.list_book_sale(&3, &seller, &buyer, &mock_token.address, &native_amount(1000));
    client.deposit_payment(&3);
    // Test 5: Double funding attempt must trigger an error block
    client.deposit_payment(&3);
}