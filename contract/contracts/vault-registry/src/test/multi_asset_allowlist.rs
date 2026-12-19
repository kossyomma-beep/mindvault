// ── Multi-asset payment allowlist tests (#396) ───────────────────────────────
//
// Acceptance criteria covered:
// - Legacy single-asset calls (no configured asset, `None`) keep working.
// - Non-allowlisted assets are rejected before any state is written.
// - Duplicate and cap errors, and removal behaviour for existing resources.

#[test]
fn allowlist_add_list_remove_round_trip() {
    let (env, _creator, admin, _settler, client) = setup_with_settler();
    let usdc_alt = Address::generate(&env);
    let eurc = Address::generate(&env);

    client.add_supported_asset(&admin, &usdc_alt);
    client.add_supported_asset(&admin, &eurc);
    assert_eq!(
        client.list_supported_assets(),
        Vec::from_array(&env, [usdc_alt.clone(), eurc.clone()])
    );

    client.remove_supported_asset(&admin, &usdc_alt);
    assert_eq!(
        client.list_supported_assets(),
        Vec::from_array(&env, [eurc.clone()])
    );
}

#[test]
fn allowlist_rejects_duplicates_unlisted_removal_and_overflow() {
    let (env, _creator, admin, _settler, client) = setup_with_settler();
    let asset = Address::generate(&env);
    client.add_supported_asset(&admin, &asset);

    assert_eq!(
        client.try_add_supported_asset(&admin, &asset),
        Err(Ok(Error::AssetAlreadySupported))
    );

    let stranger = Address::generate(&env);
    assert_eq!(
        client.try_remove_supported_asset(&admin, &stranger),
        Err(Ok(Error::AssetNotSupported))
    );

    // The list already holds one asset; fill it up to the cap, then one more fails.
    for _ in 1..MAX_SUPPORTED_ASSETS {
        let extra = Address::generate(&env);
        client.add_supported_asset(&admin, &extra);
    }
    let overflow = Address::generate(&env);
    assert_eq!(
        client.try_add_supported_asset(&admin, &overflow),
        Err(Ok(Error::AssetListFull))
    );
}

#[test]
fn legacy_resource_reports_default_asset_and_accepts_legacy_payment() {
    let (env, creator, _admin, settler, client) = setup_with_settler();
    let id = register_tagged(&env, &creator, &client, "asset-legacy", &[]);
    assert_eq!(client.get_resource_asset(&id), None);

    let payer = Address::generate(&env);
    client.record_payment(
        &settler,
        &String::from_str(&env, "asset-legacy-rcpt"),
        &id,
        &payer,
        &100i128,
        &String::from_str(&env, "asset-legacy-tx"),
    );
}

#[test]
fn payment_with_unlisted_asset_is_rejected() {
    let (env, creator, _admin, settler, client) = setup_with_settler();
    let id = register_tagged(&env, &creator, &client, "asset-unlisted", &[]);
    let stray = Address::generate(&env);
    let payer = Address::generate(&env);

    let result = client.try_record_payment_with_asset(
        &settler,
        &String::from_str(&env, "asset-unlisted-rcpt"),
        &id,
        &payer,
        &100i128,
        &String::from_str(&env, "asset-unlisted-tx"),
        &Some(stray),
    );
    assert_eq!(result, Err(Ok(Error::AssetNotSupported)));
}

#[test]
fn payment_must_match_resource_configured_asset() {
    let (env, creator, admin, settler, client) = setup_with_settler();
    let eurc = Address::generate(&env);
    let other = Address::generate(&env);
    client.add_supported_asset(&admin, &eurc);
    client.add_supported_asset(&admin, &other);

    let id = register_tagged(&env, &creator, &client, "asset-match", &[]);
    client.set_resource_asset(&creator, &id, &Some(eurc.clone()));
    assert_eq!(client.get_resource_asset(&id), Some(eurc.clone()));

    let payer = Address::generate(&env);
    // Mismatched asset is rejected.
    assert!(client
        .try_record_payment_with_asset(
            &settler,
            &String::from_str(&env, "asset-match-bad"),
            &id,
            &payer,
            &100i128,
            &String::from_str(&env, "asset-match-bad-tx"),
            &Some(other),
        )
        .is_err());

    // Matching allowlisted asset is accepted.
    client.record_payment_with_asset(
        &settler,
        &String::from_str(&env, "asset-match-ok"),
        &id,
        &payer,
        &100i128,
        &String::from_str(&env, "asset-match-ok-tx"),
        &Some(eurc.clone()),
    );
}

#[test]
fn removing_asset_keeps_existing_resource_config_but_blocks_new_payments() {
    let (env, creator, admin, settler, client) = setup_with_settler();
    let eurc = Address::generate(&env);
    client.add_supported_asset(&admin, &eurc);

    let id = register_tagged(&env, &creator, &client, "asset-removed", &[]);
    client.set_resource_asset(&creator, &id, &Some(eurc.clone()));
    client.remove_supported_asset(&admin, &eurc);

    // History-safe: the resource still reports its configured asset.
    assert_eq!(client.get_resource_asset(&id), Some(eurc.clone()));

    let payer = Address::generate(&env);
    assert_eq!(
        client.try_record_payment_with_asset(
            &settler,
            &String::from_str(&env, "asset-removed-rcpt"),
            &id,
            &payer,
            &100i128,
            &String::from_str(&env, "asset-removed-tx"),
            &Some(eurc),
        ),
        Err(Ok(Error::AssetNotSupported))
    );
}
