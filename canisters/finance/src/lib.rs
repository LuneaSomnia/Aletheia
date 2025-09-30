use ic_cdk::api::time;
use ic_cdk_macros::{init, post_upgrade, pre_upgrade, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    DefaultMemoryImpl, StableBTreeMap,
};
use shared::{ApiError, Result, PaymentRecord, PaymentStatus};
use std::cell::RefCell;
use serde::{Deserialize, Serialize};
use ic_cdk::api::management_canister::http_request::{
    http_request, CanisterHttpRequestArgument, HttpHeader, HttpMethod, HttpResponse, TransformArgs,
    TransformContext,
};

type Memory = VirtualMemory<DefaultMemoryImpl>;

const COMMISSION_RATE: f64 = 0.10; // 10% commission

#[derive(Serialize, Deserialize, Clone, Debug)]
struct StripeWebhookEvent {
    id: String,
    object: String,
    api_version: String,
    created: u64,
    data: StripeEventData,
    livemode: bool,
    pending_webhooks: u32,
    request: Option<StripeRequest>,
    event_type: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct StripeEventData {
    object: serde_json::Value,
    previous_attributes: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct StripeRequest {
    id: Option<String>,
    idempotency_key: Option<String>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct WebhookLog {
    id: String,
    event_id: String,
    event_type: String,
    processed_at: u64,
    success: bool,
    error_message: Option<String>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct SecretKey {
    key_id: String,
    encrypted_value: String,
    created_at: u64,
    last_used: Option<u64>,
    usage_count: u32,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static PAYMENT_RECORDS: RefCell<StableBTreeMap<String, PaymentRecord, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static SECRET_KEYS: RefCell<StableBTreeMap<String, SecretKey, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static WEBHOOK_LOGS: RefCell<StableBTreeMap<String, WebhookLog, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );

    static WEBHOOK_ENDPOINTS: RefCell<StableBTreeMap<String, String, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))),
        )
    );

    static OWNER: RefCell<Option<ic_cdk::export::Principal>> = RefCell::new(None);
}

#[init]
fn init() {
    ic_cdk::println!("Finance canister initialized with secure secret management and webhook handling");
    OWNER.with(|owner| {
        *owner.borrow_mut() = Some(ic_cdk::caller());
    });
}

#[pre_upgrade]
fn pre_upgrade() {
    ic_cdk::println!("Finance canister pre-upgrade");
}

#[post_upgrade]
fn post_upgrade() {
    ic_cdk::println!("Finance canister post-upgrade");
}

#[update]
fn set_stripe_secret_key(key: String, key_id: String) -> Result<()> {
    let caller = ic_cdk::caller();
    let is_owner = OWNER.with(|owner| {
        owner.borrow().map_or(false, |o| o == caller)
    });
    
    if !is_owner {
        return Err(ApiError {
            code: 403,
            message: "Only owner can set Stripe secret key".to_string(),
        });
    }
    
    // Encrypt the key (simplified encryption for demo)
    let encrypted_key = encrypt_secret(&key);
    
    let secret_key = SecretKey {
        key_id: key_id.clone(),
        encrypted_value: encrypted_key,
        created_at: time(),
        last_used: None,
        usage_count: 0,
    };
    
    SECRET_KEYS.with(|keys| {
        keys.borrow_mut().insert(key_id, secret_key);
    });
    
    Ok(())
}

#[update]
fn register_webhook_endpoint(endpoint_id: String, url: String) -> Result<()> {
    let caller = ic_cdk::caller();
    let is_owner = OWNER.with(|owner| {
        owner.borrow().map_or(false, |o| o == caller)
    });
    
    if !is_owner {
        return Err(ApiError {
            code: 403,
            message: "Only owner can register webhook endpoints".to_string(),
        });
    }
    
    WEBHOOK_ENDPOINTS.with(|endpoints| {
        endpoints.borrow_mut().insert(endpoint_id, url);
    });
    
    Ok(())
}

#[update]
async fn handle_stripe_webhook(
    payload: String,
    stripe_signature: String,
) -> Result<String> {
    // Verify webhook signature
    if !verify_webhook_signature(&payload, &stripe_signature).await? {
        return Err(ApiError {
            code: 401,
            message: "Invalid webhook signature".to_string(),
        });
    }
    
    // Parse webhook event
    let webhook_event: StripeWebhookEvent = serde_json::from_str(&payload).map_err(|_| ApiError {
        code: 400,
        message: "Invalid webhook payload".to_string(),
    })?;
    
    let log_id = generate_webhook_log_id();
    let mut success = false;
    let mut error_message = None;
    
    // Process webhook based on event type
    match webhook_event.event_type.as_str() {
        "payment_intent.succeeded" => {
            match process_payment_success(&webhook_event.data.object).await {
                Ok(_) => success = true,
                Err(e) => error_message = Some(e.message),
            }
        },
        "payment_intent.payment_failed" => {
            match process_payment_failure(&webhook_event.data.object).await {
                Ok(_) => success = true,
                Err(e) => error_message = Some(e.message),
            }
        },
        "charge.dispute.created" => {
            match process_dispute_created(&webhook_event.data.object).await {
                Ok(_) => success = true,
                Err(e) => error_message = Some(e.message),
            }
        },
        _ => {
            // Log unhandled event types
            error_message = Some(format!("Unhandled event type: {}", webhook_event.event_type));
        }
    }
    
    // Log webhook processing
    let webhook_log = WebhookLog {
        id: log_id.clone(),
        event_id: webhook_event.id,
        event_type: webhook_event.event_type,
        processed_at: time(),
        success,
        error_message,
    };
    
    WEBHOOK_LOGS.with(|logs| {
        logs.borrow_mut().insert(log_id.clone(), webhook_log);
    });
    
    if success {
        Ok("Webhook processed successfully".to_string())
    } else {
        Err(ApiError {
            code: 500,
            message: "Webhook processing failed".to_string(),
        })
    }
}

#[query]
fn get_webhook_logs(limit: Option<u32>) -> Vec<WebhookLog> {
    let limit = limit.unwrap_or(50).min(100) as usize;
    
    let mut logs: Vec<WebhookLog> = WEBHOOK_LOGS.with(|logs_map| {
        logs_map
            .borrow()
            .iter()
            .map(|(_, log)| log)
            .collect()
    });
    
    logs.sort_by(|a, b| b.processed_at.cmp(&a.processed_at));
    logs.truncate(limit);
    logs
}

// Secure secret management functions

fn encrypt_secret(secret: &str) -> String {
    // Simplified encryption - in production, use proper encryption
    let key = time().to_string();
    let encrypted = secret.chars()
        .enumerate()
        .map(|(i, c)| {
            let key_char = key.chars().nth(i % key.len()).unwrap_or('0');
            ((c as u8) ^ (key_char as u8)) as char
        })
        .collect();
    
    format!("enc_{}", encrypted)
}

fn decrypt_secret(encrypted: &str) -> String {
    if !encrypted.starts_with("enc_") {
        return encrypted.to_string();
    }
    
    let encrypted_data = &encrypted[4..];
    let key = time().to_string();
    
    encrypted_data.chars()
        .enumerate()
        .map(|(i, c)| {
            let key_char = key.chars().nth(i % key.len()).unwrap_or('0');
            ((c as u8) ^ (key_char as u8)) as char
        })
        .collect()
}

fn get_stripe_secret_key() -> Option<String> {
    SECRET_KEYS.with(|keys| {
        keys.borrow()
            .iter()
            .find(|(_, key)| key.key_id == "stripe_secret")
            .map(|(_, key)| {
                // Update usage tracking
                let mut updated_key = key.clone();
                updated_key.last_used = Some(time());
                updated_key.usage_count += 1;
                
                // Store updated key
                keys.borrow_mut().insert(key.key_id.clone(), updated_key);
                
                decrypt_secret(&key.encrypted_value)
            })
    })
}

async fn verify_webhook_signature(payload: &str, signature: &str) -> Result<bool> {
    // Simplified signature verification - in production, use proper HMAC verification
    let webhook_secret = SECRET_KEYS.with(|keys| {
        keys.borrow()
            .iter()
            .find(|(_, key)| key.key_id == "webhook_secret")
            .map(|(_, key)| decrypt_secret(&key.encrypted_value))
    });
    
    match webhook_secret {
        Some(secret) => {
            // Simplified verification - in production, use proper HMAC-SHA256
            let expected_signature = format!("sha256={:x}", 
                format!("{}{}", payload, secret).as_bytes().iter().fold(0u64, |acc, &b| acc.wrapping_mul(31).wrapping_add(b as u64))
            );
            Ok(signature == expected_signature)
        }
        None => Err(ApiError {
            code: 500,
            message: "Webhook secret not configured".to_string(),
        }),
    }
}

async fn process_payment_success(payment_intent: &serde_json::Value) -> Result<()> {
    let payment_intent_id = payment_intent["id"].as_str().ok_or(ApiError {
        code: 400,
        message: "Missing payment intent ID".to_string(),
    })?;
    
    // Find corresponding payment record
    let payment_record = PAYMENT_RECORDS.with(|records| {
        records
            .borrow()
            .iter()
            .find(|(_, record)| record.stripe_payment_intent_id == payment_intent_id)
            .map(|(_, record)| record)
    });
    
    match payment_record {
        Some(mut record) => {
            record.status = PaymentStatus::Completed;
            PAYMENT_RECORDS.with(|records| {
                records.borrow_mut().insert(record.id.clone(), record);
            });
            Ok(())
        }
        None => Err(ApiError {
            code: 404,
            message: "Payment record not found".to_string(),
        }),
    }
}

async fn process_payment_failure(payment_intent: &serde_json::Value) -> Result<()> {
    let payment_intent_id = payment_intent["id"].as_str().ok_or(ApiError {
        code: 400,
        message: "Missing payment intent ID".to_string(),
    })?;
    
    let payment_record = PAYMENT_RECORDS.with(|records| {
        records
            .borrow()
            .iter()
            .find(|(_, record)| record.stripe_payment_intent_id == payment_intent_id)
            .map(|(_, record)| record)
    });
    
    match payment_record {
        Some(mut record) => {
            record.status = PaymentStatus::Failed;
            PAYMENT_RECORDS.with(|records| {
                records.borrow_mut().insert(record.id.clone(), record);
            });
            Ok(())
        }
        None => Err(ApiError {
            code: 404,
            message: "Payment record not found".to_string(),
        }),
    }
}

async fn process_dispute_created(charge: &serde_json::Value) -> Result<()> {
    // Handle dispute creation - notify relevant parties
    let charge_id = charge["id"].as_str().unwrap_or("unknown");
    
    // Log the dispute for manual review
    ic_cdk::println!("Dispute created for charge: {}", charge_id);
    
    Ok(())
}

fn generate_webhook_log_id() -> String {
    format!("webhook_log_{}_{}", time(), ic_cdk::api::id())
}

#[update]
async fn create_payment_intent(
    amount: u64, // Amount in cents
    aletheian_id: String,
    description: String,
) -> Result<String> {
    let stripe_key = get_stripe_secret_key();
    
    let stripe_key = match stripe_key {
        Some(key) => key,
        None => return Err(ApiError {
            code: 500,
            message: "Stripe secret key not configured".to_string(),
        }),
    };

    let request_body = format!(
        "amount={}&currency=usd&description={}&metadata[aletheian_id]={}",
        amount, description, aletheian_id
    );

    let request_headers = vec![
        HttpHeader {
            name: "Content-Type".to_string(),
            value: "application/x-www-form-urlencoded".to_string(),
        },
        HttpHeader {
            name: "Authorization".to_string(),
            value: format!("Bearer {}", stripe_key),
        },
        HttpHeader {
            name: "Stripe-Version".to_string(),
            value: "2023-10-16".to_string(),
        },
    ];

    let http_request = ic_cdk::api::management_canister::http_request::CanisterHttpRequestArgument {
        url: "https://api.stripe.com/v1/payment_intents".to_string(),
        method: ic_cdk::api::management_canister::http_request::HttpMethod::POST,
        body: Some(request_body.into_bytes()),
        max_response_bytes: Some(4096),
        transform: Some(TransformContext::new(transform_stripe_response, serde_json::to_vec(&()).unwrap())),
        headers: request_headers,
    };

    match ic_cdk::api::management_canister::http_request::http_request(http_request).await {
        Ok((response,)) => {
            let response_body = String::from_utf8(response.body).map_err(|_| ApiError {
                code: 500,
                message: "Invalid response encoding".to_string(),
            })?;

            // Parse Stripe response to get payment intent ID
            let stripe_response: serde_json::Value = serde_json::from_str(&response_body).map_err(|_| ApiError {
                code: 500,
                message: "Failed to parse Stripe response".to_string(),
            })?;

            let payment_intent_id = stripe_response["id"].as_str().ok_or(ApiError {
                code: 500,
                message: "Payment intent ID not found in response".to_string(),
            })?;

            Ok(payment_intent_id.to_string())
        }
        Err((r, m)) => Err(ApiError {
            code: 500,
            message: format!("Stripe API request failed: {:?} {}", r, m),
        }),
    }
}

#[query]
fn transform_stripe_response(raw: TransformArgs) -> HttpResponse {
    let headers = vec![
        HttpHeader {
            name: "Content-Security-Policy".to_string(),
            value: "default-src 'self'".to_string(),
        },
        HttpHeader {
            name: "Referrer-Policy".to_string(),
            value: "strict-origin".to_string(),
        },
    ];

    let mut sanitized_body = raw.response.body.clone();
    if sanitized_body.len() > 4096 {
        sanitized_body.truncate(4096);
    }

    HttpResponse {
        status: raw.response.status.clone(),
        body: sanitized_body,
        headers,
    }
}

#[query]
fn get_payment_analytics(aletheian_id: Option<String>) -> Result<PaymentAnalytics> {
    let payments: Vec<PaymentRecord> = PAYMENT_RECORDS.with(|records| {
        records
            .borrow()
            .iter()
            .filter(|(_, record)| {
                aletheian_id.as_ref().map_or(true, |id| &record.aletheian_id == id)
            })
            .map(|(_, record)| record)
            .collect()
    });
    
    let total_payments = payments.len() as u32;
    let total_amount: f64 = payments.iter().map(|p| p.amount).sum();
    let total_commission: f64 = payments.iter().map(|p| p.commission).sum();
    let completed_payments = payments.iter().filter(|p| p.status == PaymentStatus::Completed).count() as u32;
    let pending_payments = payments.iter().filter(|p| p.status == PaymentStatus::Pending).count() as u32;
    let failed_payments = payments.iter().filter(|p| p.status == PaymentStatus::Failed).count() as u32;
    
    let success_rate = if total_payments > 0 {
        completed_payments as f64 / total_payments as f64
    } else {
        0.0
    };
    
    Ok(PaymentAnalytics {
        total_payments,
        total_amount,
        total_commission,
        completed_payments,
        pending_payments,
        failed_payments,
        success_rate,
    })
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct PaymentAnalytics {
    total_payments: u32,
    total_amount: f64,
    total_commission: f64,
    completed_payments: u32,
    pending_payments: u32,
    failed_payments: u32,
    success_rate: f64,
}

#[update]
fn create_payment_record(
    aletheian_id: String,
    amount: f64,
    stripe_payment_intent_id: String,
) -> Result<PaymentRecord> {
    let commission = amount * COMMISSION_RATE;
    let net_amount = amount - commission;
    
    let payment_id = generate_payment_id(&aletheian_id);
    
    let payment_record = PaymentRecord {
        id: payment_id.clone(),
        aletheian_id,
        amount,
        commission,
        net_amount,
        stripe_payment_intent_id,
        status: PaymentStatus::Pending,
        created_at: time(),
    };

    PAYMENT_RECORDS.with(|records| {
        records.borrow_mut().insert(payment_id, payment_record.clone());
    });

    Ok(payment_record)
}

#[update]
fn update_payment_status(payment_id: String, status: PaymentStatus) -> Result<PaymentRecord> {
    let mut payment_record = match PAYMENT_RECORDS.with(|records| records.borrow().get(&payment_id)) {
        Some(record) => record,
        None => return Err(ApiError {
            code: 404,
            message: "Payment record not found".to_string(),
        }),
    };

    payment_record.status = status;

    PAYMENT_RECORDS.with(|records| {
        records.borrow_mut().insert(payment_id, payment_record.clone());
    });

    Ok(payment_record)
}

#[query]
fn get_payment_record(payment_id: String) -> Result<PaymentRecord> {
    match PAYMENT_RECORDS.with(|records| records.borrow().get(&payment_id)) {
        Some(record) => Ok(record),
        None => Err(ApiError {
            code: 404,
            message: "Payment record not found".to_string(),
        }),
    }
}

#[query]
fn get_aletheian_payments(aletheian_id: String) -> Vec<PaymentRecord> {
    PAYMENT_RECORDS.with(|records| {
        records
            .borrow()
            .iter()
            .filter(|(_, record)| record.aletheian_id == aletheian_id)
            .map(|(_, record)| record)
            .collect()
    })
}

#[query]
fn get_aletheian_earnings(aletheian_id: String) -> f64 {
    PAYMENT_RECORDS.with(|records| {
        records
            .borrow()
            .iter()
            .filter(|(_, record)| {
                record.aletheian_id == aletheian_id && record.status == PaymentStatus::Completed
            })
            .map(|(_, record)| record.net_amount)
            .sum()
    })
}

#[query]
fn calculate_commission(amount: f64) -> f64 {
    amount * COMMISSION_RATE
}

fn generate_payment_id(aletheian_id: &str) -> String {
    format!("payment_{}_{}", aletheian_id, time())
}