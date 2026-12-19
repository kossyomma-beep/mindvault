// ── Batch TTL extension entrypoint tests (#399) ──────────────────────────────
//
// Acceptance criteria covered:
// - Keepers bump TTL for a batch of resources in one call.
// - Missing ids are reported `extended = false` without failing the batch.
// - Empty vectors, oversized batches and invalid bounds return explicit errors.

#[test]
fn batch_ttl_rejects_empty_oversized_and_bad_bounds() {
    let (env, _creator, client) = setup();
    let limits = client.registry_ttl_limits();

    let empty: Vec<String> = Vec::new(&env);
    assert_eq!(
        client.try_extend_resources_ttl_many(&empty, &1u32, &limits.max_ttl),
        Err(Ok(Error::EmptyTtlBatch))
    );

    let mut oversized: Vec<String> = Vec::new(&env);
    for i in 0..(limits.max_batch + 1) {
        oversized.push_back(String::from_str(&env, &format!("big{}", i)));
    }
    assert_eq!(
        client.try_extend_resources_ttl_many(&oversized, &1u32, &limits.max_ttl),
        Err(Ok(Error::BatchTooLarge))
    );

    // threshold > extend_to
    assert_eq!(
        client.try_extend_registry_instance_ttl(&5u32, &4u32),
        Err(Ok(Error::InvalidTtlBounds))
    );
    // extend_to == 0
    assert_eq!(
        client.try_extend_registry_instance_ttl(&0u32, &0u32),
        Err(Ok(Error::InvalidTtlBounds))
    );
    // extend_to above the ledger ceiling
    assert_eq!(
        client.try_extend_registry_instance_ttl(&0u32, &(limits.max_ttl + 1)),
        Err(Ok(Error::InvalidTtlBounds))
    );
}

#[test]
fn batch_ttl_extends_existing_and_reports_missing_ids() {
    let (env, creator, client) = setup();
    let limits = client.registry_ttl_limits();
    let id = register_tagged(&env, &creator, &client, "ttl-batch-1", &[]);

    let ids = Vec::from_array(
        &env,
        [id.clone(), String::from_str(&env, "ttl-batch-missing")],
    );
    let results = client.extend_resources_ttl_many(&ids, &(limits.max_ttl - 1), &limits.max_ttl);

    assert_eq!(results.len(), 2);
    assert!(results.get(0).unwrap().extended);
    assert!(!results.get(1).unwrap().extended);
    assert_eq!(
        resource_storage_ttl(&env, &client.address, &id),
        limits.max_ttl
    );
}

#[test]
fn registry_instance_ttl_accepts_valid_bounds() {
    let (_env, _creator, client) = setup();
    let limits = client.registry_ttl_limits();
    // Permissionless: no auth setup needed beyond the default mock.
    client.extend_registry_instance_ttl(&(limits.max_ttl - 1), &limits.max_ttl);
}
