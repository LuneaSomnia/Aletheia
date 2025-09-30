#[cfg(test)]
mod tests {
    use super::*;
    use shared::PaymentStatus;

    #[test]
    fn test_create_payment_record() {
        let result = create_payment_record(
            "aletheian_123".to_string(),
            100.0,
            "pi_test_payment_intent".to_string(),
        );

        assert!(result.is_ok());
        let payment = result.unwrap();
        
        assert_eq!(payment.aletheian_id, "aletheian_123");
        assert_eq!(payment.amount, 100.0);
        assert_eq!(payment.commission, 10.0); // 10% of 100
        assert_eq!(payment.net_amount, 90.0); // 100 - 10
        assert_eq!(payment.stripe_payment_intent_id, "pi_test_payment_intent");
        assert_eq!(payment.status, PaymentStatus::Pending);
        assert!(payment.created_at > 0);
    }

    #[test]
    fn test_commission_calculation() {
        let test_cases = vec![
            (100.0, 10.0),
            (50.0, 5.0),
            (250.0, 25.0),
            (0.0, 0.0),
        ];

        for (amount, expected_commission) in test_cases {
            let commission = calculate_commission(amount);
            assert_eq!(commission, expected_commission);
        }
    }

    #[test]
    fn test_update_payment_status() {
        // Create a payment record
        let payment = create_payment_record(
            "aletheian_456".to_string(),
            200.0,
            "pi_test_update".to_string(),
        ).unwrap();

        // Update status to completed
        let updated = update_payment_status(
            payment.id.clone(),
            PaymentStatus::Completed,
        );

        assert!(updated.is_ok());
        let updated_payment = updated.unwrap();
        assert_eq!(updated_payment.id, payment.id);
        assert_eq!(updated_payment.status, PaymentStatus::Completed);
        assert_eq!(updated_payment.amount, 200.0);
        assert_eq!(updated_payment.commission, 20.0);
        assert_eq!(updated_payment.net_amount, 180.0);
    }

    #[test]
    fn test_update_nonexistent_payment() {
        let result = update_payment_status(
            "nonexistent_payment".to_string(),
            PaymentStatus::Completed,
        );

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.code, 404);
        assert_eq!(error.message, "Payment record not found");
    }

    #[test]
    fn test_get_payment_record() {
        let payment = create_payment_record(
            "aletheian_789".to_string(),
            150.0,
            "pi_test_get".to_string(),
        ).unwrap();

        let retrieved = get_payment_record(payment.id.clone());
        assert!(retrieved.is_ok());

        let retrieved_payment = retrieved.unwrap();
        assert_eq!(retrieved_payment.id, payment.id);
        assert_eq!(retrieved_payment.aletheian_id, "aletheian_789");
        assert_eq!(retrieved_payment.amount, 150.0);
        assert_eq!(retrieved_payment.stripe_payment_intent_id, "pi_test_get");
    }

    #[test]
    fn test_get_nonexistent_payment_record() {
        let result = get_payment_record("nonexistent_id".to_string());
        assert!(result.is_err());

        let error = result.unwrap_err();
        assert_eq!(error.code, 404);
        assert_eq!(error.message, "Payment record not found");
    }

    #[test]
    fn test_get_aletheian_payments() {
        let aletheian_id = "aletheian_multi".to_string();

        // Create multiple payments for the same Aletheian
        let payment1 = create_payment_record(
            aletheian_id.clone(),
            100.0,
            "pi_multi_1".to_string(),
        ).unwrap();

        let payment2 = create_payment_record(
            aletheian_id.clone(),
            200.0,
            "pi_multi_2".to_string(),
        ).unwrap();

        // Create payment for different Aletheian
        create_payment_record(
            "different_aletheian".to_string(),
            300.0,
            "pi_different".to_string(),
        ).unwrap();

        let aletheian_payments = get_aletheian_payments(aletheian_id);
        assert_eq!(aletheian_payments.len(), 2);

        let payment_ids: Vec<String> = aletheian_payments.iter()
            .map(|p| p.id.clone())
            .collect();
        assert!(payment_ids.contains(&payment1.id));
        assert!(payment_ids.contains(&payment2.id));

        // Verify all payments belong to the correct Aletheian
        for payment in &aletheian_payments {
            assert_eq!(payment.aletheian_id, "aletheian_multi");
        }
    }

    #[test]
    fn test_get_aletheian_earnings() {
        let aletheian_id = "aletheian_earnings".to_string();

        // Create payments with different statuses
        let payment1 = create_payment_record(
            aletheian_id.clone(),
            100.0, // net: 90.0
            "pi_earnings_1".to_string(),
        ).unwrap();

        let payment2 = create_payment_record(
            aletheian_id.clone(),
            200.0, // net: 180.0
            "pi_earnings_2".to_string(),
        ).unwrap();

        let payment3 = create_payment_record(
            aletheian_id.clone(),
            50.0, // net: 45.0
            "pi_earnings_3".to_string(),
        ).unwrap();

        // Mark first two as completed
        update_payment_status(payment1.id, PaymentStatus::Completed).unwrap();
        update_payment_status(payment2.id, PaymentStatus::Completed).unwrap();
        // Leave payment3 as pending

        let total_earnings = get_aletheian_earnings(aletheian_id);
        // Should only include completed payments: 90.0 + 180.0 = 270.0
        assert_eq!(total_earnings, 270.0);
    }

    #[test]
    fn test_get_aletheian_earnings_no_completed() {
        let aletheian_id = "aletheian_no_earnings".to_string();

        // Create payment but don't mark as completed
        create_payment_record(
            aletheian_id.clone(),
            100.0,
            "pi_no_earnings".to_string(),
        ).unwrap();

        let total_earnings = get_aletheian_earnings(aletheian_id);
        assert_eq!(total_earnings, 0.0);
    }

    #[test]
    fn test_payment_statuses() {
        let aletheian_id = "aletheian_status_test".to_string();
        let payment = create_payment_record(
            aletheian_id,
            100.0,
            "pi_status_test".to_string(),
        ).unwrap();

        // Test all status transitions
        let statuses = vec![
            PaymentStatus::Pending,
            PaymentStatus::Completed,
            PaymentStatus::Failed,
            PaymentStatus::Refunded,
        ];

        for status in statuses {
            let updated = update_payment_status(
                payment.id.clone(),
                status.clone(),
            ).unwrap();
            assert_eq!(updated.status, status);
        }
    }

    #[test]
    fn test_payment_id_generation() {
        let payment1 = create_payment_record(
            "aletheian_1".to_string(),
            100.0,
            "pi_1".to_string(),
        ).unwrap();

        let payment2 = create_payment_record(
            "aletheian_2".to_string(),
            200.0,
            "pi_2".to_string(),
        ).unwrap();

        // IDs should be unique
        assert_ne!(payment1.id, payment2.id);

        // IDs should follow expected format
        assert!(payment1.id.starts_with("payment_aletheian_1_"));
        assert!(payment2.id.starts_with("payment_aletheian_2_"));
    }

    #[test]
    fn test_commission_rate_constant() {
        assert_eq!(COMMISSION_RATE, 0.10);
    }

    #[test]
    fn test_large_payment_amounts() {
        let large_amount = 10000.0;
        let payment = create_payment_record(
            "aletheian_large".to_string(),
            large_amount,
            "pi_large".to_string(),
        ).unwrap();

        assert_eq!(payment.amount, large_amount);
        assert_eq!(payment.commission, large_amount * COMMISSION_RATE);
        assert_eq!(payment.net_amount, large_amount * (1.0 - COMMISSION_RATE));
    }

    #[test]
    fn test_zero_amount_payment() {
        let payment = create_payment_record(
            "aletheian_zero".to_string(),
            0.0,
            "pi_zero".to_string(),
        ).unwrap();

        assert_eq!(payment.amount, 0.0);
        assert_eq!(payment.commission, 0.0);
        assert_eq!(payment.net_amount, 0.0);
    }

    #[test]
    fn test_fractional_amounts() {
        let amount = 99.99;
        let payment = create_payment_record(
            "aletheian_fractional".to_string(),
            amount,
            "pi_fractional".to_string(),
        ).unwrap();

        let expected_commission = amount * COMMISSION_RATE;
        let expected_net = amount - expected_commission;

        assert_eq!(payment.amount, amount);
        assert_eq!(payment.commission, expected_commission);
        assert_eq!(payment.net_amount, expected_net);
    }
}