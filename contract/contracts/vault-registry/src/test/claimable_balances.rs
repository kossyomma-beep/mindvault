// ── Pull-based claimable balance tests (#397) ────────────────────────────────
//
// Acceptance criteria covered:
// - Settling a payment credits the creator's claimable balance.
// - Over-claiming and zero/negative claims revert cleanly.
// - Property test: balances are conserved across arbitrary claim sequences.

#[test]
fn settle_accrues_claimable_and_over_claim_reverts() {
    let (env, creator, _admin, settler, client) = setup_with_settler();
    let id = register_tagged(&env, &creator, &client, "claim-basic", &[]);
    let payer = Address::generate(&env);
    let receipt = String::from_str(&env, "claim-basic-rcpt");
    client.record_payment(
        &settler,
        &receipt,
        &id,
        &payer,
        &100i128,
        &String::from_str(&env, "claim-basic-tx"),
    );
    client.settle_payment(&settler, &receipt);

    let accrued = client.get_claimable_balance(&creator, &None);
    assert!(accrued > 0);

    assert_eq!(
        client.try_claim_balance(&creator, &None, &(accrued + 1)),
        Err(Ok(Error::InsufficientClaimable))
    );
    assert_eq!(
        client.try_claim_balance(&creator, &None, &0i128),
        Err(Ok(Error::InvalidPaymentAmount))
    );

    assert_eq!(client.claim_balance(&creator, &None, &accrued), 0);
    assert_eq!(client.get_claimable_balance(&creator, &None), 0);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]
    #[test]
    fn claims_conserve_accrued_balance(chunks in proptest::collection::vec(1i128..=40i128, 1..6)) {
        let (env, creator, _admin, settler, client) = setup_with_settler();
        let id = register_tagged(&env, &creator, &client, "claim-prop", &[]);
        let payer = Address::generate(&env);
        let receipt = String::from_str(&env, "claim-prop-rcpt");
        client.record_payment(
            &settler,
            &receipt,
            &id,
            &payer,
            &100i128,
            &String::from_str(&env, "claim-prop-tx"),
        );
        client.settle_payment(&settler, &receipt);

        let mut remaining = client.get_claimable_balance(&creator, &None);
        for chunk in chunks {
            if chunk > remaining {
                prop_assert_eq!(
                    client.try_claim_balance(&creator, &None, &chunk),
                    Err(Ok(Error::InsufficientClaimable))
                );
            } else {
                remaining -= chunk;
                prop_assert_eq!(client.claim_balance(&creator, &None, &chunk), remaining);
            }
            prop_assert_eq!(client.get_claimable_balance(&creator, &None), remaining);
        }
    }
}
