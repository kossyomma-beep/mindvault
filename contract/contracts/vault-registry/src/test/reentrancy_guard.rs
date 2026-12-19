// ── Reentrancy guard tests (#398) ────────────────────────────────────────────
//
// The guard lives in temporary storage (`AuxKey::ReentrancyLock`). These tests
// simulate a re-entrant call by holding the lock while calling each guarded
// entry point, then check that the call traps with `ReentrantCall` and that
// sequential calls afterwards succeed (no stale lock).
//
// Note: no mock token contract is used. The payment, refund and lease paths do
// not invoke an external token contract, so a token callback cannot re-enter
// them today; the lock is tested directly instead.

#[test]
fn guarded_entrypoints_trap_when_lock_is_held() {
    let (env, creator, _admin, settler, client) = setup_with_settler();
    let id = register_tagged(&env, &creator, &client, "rg-held", &[]);
    let payer = Address::generate(&env);
    let receipt = String::from_str(&env, "rg-held-rcpt");
    client.record_payment(
        &settler,
        &receipt,
        &id,
        &payer,
        &100i128,
        &String::from_str(&env, "rg-held-tx"),
    );
    client.settle_payment(&settler, &receipt);

    let contract = client.address.clone();
    env.as_contract(&contract, || {
        env.storage()
            .temporary()
            .set(&AuxKey::ReentrancyLock, &true);
    });

    assert_eq!(
        client.try_settle_payment(&settler, &receipt),
        Err(Ok(Error::ReentrantCall))
    );
    assert_eq!(
        client.try_record_creator_refund(
            &creator,
            &String::from_str(&env, "rg-held-refund"),
            &receipt,
            &payer,
            &10i128,
            &String::from_str(&env, "rg-held-refund-tx"),
        ),
        Err(Ok(Error::ReentrantCall))
    );
    let holder = Address::generate(&env);
    let price = client.lease_price(&id, &LeaseTier::Hour);
    assert_eq!(
        client.try_buy_lease(
            &holder,
            &id,
            &LeaseTier::Hour,
            &price,
            &String::from_str(&env, "rg-held-lease-tx"),
        ),
        Err(Ok(Error::ReentrantCall))
    );
}

#[test]
fn sequential_guarded_calls_leave_no_stale_lock() {
    let (env, creator, _admin, settler, client) = setup_with_settler();
    let id = register_tagged(&env, &creator, &client, "rg-seq", &[]);
    let payer = Address::generate(&env);
    let receipt = String::from_str(&env, "rg-seq-rcpt");
    client.record_payment(
        &settler,
        &receipt,
        &id,
        &payer,
        &100i128,
        &String::from_str(&env, "rg-seq-tx"),
    );
    // A failing guarded call must release the lock on its error path.
    assert!(client
        .try_record_creator_refund(
            &creator,
            &String::from_str(&env, "rg-seq-bad-refund"),
            &String::from_str(&env, "rg-seq-missing"),
            &payer,
            &10i128,
            &String::from_str(&env, "rg-seq-bad-refund-tx"),
        )
        .is_err());

    client.settle_payment(&settler, &receipt);

    let holder = Address::generate(&env);
    let price = client.lease_price(&id, &LeaseTier::Hour);
    client.buy_lease(
        &holder,
        &id,
        &LeaseTier::Hour,
        &price,
        &String::from_str(&env, "rg-seq-lease-tx"),
    );
}
