use ic_cdk::api::time;
use ic_cdk_macros::{init, post_upgrade, pre_upgrade, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    DefaultMemoryImpl, StableBTreeMap,
};
use shared::{ApiError, Result, User, UserRole};
use std::cell::RefCell;

type Memory = VirtualMemory<DefaultMemoryImpl>;

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct Session {
    user_id: String,
    created_at: u64,
    expires_at: u64,
    last_activity: u64,
    device_info: Option<String>,
    ip_address: Option<String>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct PasswordHash {
    hash: String,
    salt: String,
    iterations: u32,
    algorithm: String,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct PasswordResetToken {
    user_id: String,
    token: String,
    expires_at: u64,
    used: bool,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct MFASecret {
    user_id: String,
    secret: String,
    enabled: bool,
    backup_codes: Vec<String>,
    created_at: u64,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static USERS: RefCell<StableBTreeMap<String, User, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static SESSIONS: RefCell<StableBTreeMap<String, Session, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static PASSWORD_HASHES: RefCell<StableBTreeMap<String, PasswordHash, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );

    static PASSWORD_RESET_TOKENS: RefCell<StableBTreeMap<String, PasswordResetToken, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))),
        )
    );

    static MFA_SECRETS: RefCell<StableBTreeMap<String, MFASecret, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(4))),
        )
    );

    static FAILED_LOGIN_ATTEMPTS: RefCell<StableBTreeMap<String, u32, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(5))),
        )
    );
}

const SESSION_DURATION: u64 = 24 * 60 * 60 * 1_000_000_000; // 24 hours in nanoseconds
const PASSWORD_RESET_DURATION: u64 = 60 * 60 * 1_000_000_000; // 1 hour in nanoseconds
const MAX_FAILED_ATTEMPTS: u32 = 5;
const LOCKOUT_DURATION: u64 = 30 * 60 * 1_000_000_000; // 30 minutes in nanoseconds

#[init]
fn init() {
    ic_cdk::println!("Auth canister initialized with enhanced security");
}

#[pre_upgrade]
fn pre_upgrade() {
    ic_cdk::println!("Auth canister pre-upgrade");
}

#[post_upgrade]
fn post_upgrade() {
    ic_cdk::println!("Auth canister post-upgrade");
}

#[update]
fn register_user(email: String, password: String, role: UserRole) -> Result<User> {
    // Validate email format
    if !is_valid_email(&email) {
        return Err(ApiError {
            code: 400,
            message: "Invalid email format".to_string(),
        });
    }

    // Validate password strength
    if let Err(msg) = validate_password_strength(&password) {
        return Err(ApiError {
            code: 400,
            message: msg,
        });
    }

    let user_id = generate_user_id(&email);
    
    // Check if user already exists
    if USERS.with(|users| users.borrow().contains_key(&user_id)) {
        return Err(ApiError {
            code: 409,
            message: "User already exists".to_string(),
        });
    }

    // Hash password with salt
    let password_hash = hash_password(&password);
    
    let user = User {
        id: user_id.clone(),
        email: email.clone(),
        role,
        created_at: time(),
        is_active: true,
    };

    USERS.with(|users| {
        users.borrow_mut().insert(user_id.clone(), user.clone());
    });

    PASSWORD_HASHES.with(|hashes| {
        hashes.borrow_mut().insert(user_id, password_hash);
    });

    Ok(user)
}

#[update]
fn login(email: String, password: String) -> Result<String> {
    let user_id = generate_user_id(&email);
    
    // Check for account lockout
    if is_account_locked(&user_id) {
        return Err(ApiError {
            code: 423,
            message: "Account temporarily locked due to too many failed attempts".to_string(),
        });
    }
    
    // Get user and verify password
    let user = match USERS.with(|users| users.borrow().get(&user_id)) {
        Some(user) => user,
        None => return Err(ApiError {
            code: 401,
            message: "Invalid credentials".to_string(),
        }),
    };

    if !user.is_active {
        return Err(ApiError {
            code: 403,
            message: "Account is inactive".to_string(),
        });
    }

    // Verify password
    let password_hash = PASSWORD_HASHES.with(|hashes| {
        hashes.borrow().get(&user_id)
    });

    match password_hash {
        Some(hash) => {
            if !verify_password(&password, &hash) {
                increment_failed_attempts(&user_id);
                return Err(ApiError {
                    code: 401,
                    message: "Invalid credentials".to_string(),
                });
            }
        }
        None => return Err(ApiError {
            code: 401,
            message: "Invalid credentials".to_string(),
        }),
    }

    // Reset failed attempts on successful login
    reset_failed_attempts(&user_id);

    // Clean up expired sessions for this user
    cleanup_expired_sessions(&user_id);

    // Create new session
    let session_token = generate_session_token(&user_id);
    let session = Session {
        user_id: user_id.clone(),
        created_at: time(),
        expires_at: time() + SESSION_DURATION,
        last_activity: time(),
        device_info: None, // Could be extracted from request headers
        ip_address: None,  // Could be extracted from request
    };

    SESSIONS.with(|sessions| {
        sessions.borrow_mut().insert(session_token.clone(), session);
    });

    Ok(session_token)
}

#[update]
fn login_with_mfa(email: String, password: String, mfa_code: String) -> Result<String> {
    let user_id = generate_user_id(&email);
    
    // First verify password (reuse login logic)
    let basic_login_result = login(email.clone(), password);
    if basic_login_result.is_err() {
        return basic_login_result;
    }
    
    // Verify MFA code
    let mfa_secret = MFA_SECRETS.with(|secrets| {
        secrets.borrow().get(&user_id)
    });
    
    match mfa_secret {
        Some(secret) if secret.enabled => {
            if !verify_mfa_code(&secret.secret, &mfa_code) {
                return Err(ApiError {
                    code: 401,
                    message: "Invalid MFA code".to_string(),
                });
            }
        }
        _ => {
            return Err(ApiError {
                code: 400,
                message: "MFA not enabled for this account".to_string(),
            });
        }
    }
    
    basic_login_result
}

#[update]
fn enable_mfa(session_token: String) -> Result<String> {
    let user_id = match get_user_from_session(&session_token) {
        Some(id) => id,
        None => return Err(ApiError {
            code: 401,
            message: "Invalid session".to_string(),
        }),
    };
    
    let secret = generate_mfa_secret();
    let backup_codes = generate_backup_codes();
    
    let mfa_secret = MFASecret {
        user_id: user_id.clone(),
        secret: secret.clone(),
        enabled: false, // User must confirm setup
        backup_codes,
        created_at: time(),
    };
    
    MFA_SECRETS.with(|secrets| {
        secrets.borrow_mut().insert(user_id, mfa_secret);
    });
    
    Ok(secret) // Return secret for QR code generation
}

#[update]
fn confirm_mfa_setup(session_token: String, mfa_code: String) -> Result<()> {
    let user_id = match get_user_from_session(&session_token) {
        Some(id) => id,
        None => return Err(ApiError {
            code: 401,
            message: "Invalid session".to_string(),
        }),
    };
    
    let mut mfa_secret = match MFA_SECRETS.with(|secrets| secrets.borrow().get(&user_id)) {
        Some(secret) => secret,
        None => return Err(ApiError {
            code: 404,
            message: "MFA setup not found".to_string(),
        }),
    };
    
    if !verify_mfa_code(&mfa_secret.secret, &mfa_code) {
        return Err(ApiError {
            code: 401,
            message: "Invalid MFA code".to_string(),
        });
    }
    
    mfa_secret.enabled = true;
    MFA_SECRETS.with(|secrets| {
        secrets.borrow_mut().insert(user_id, mfa_secret);
    });
    
    Ok(())
}

#[update]
fn disable_mfa(session_token: String, password: String) -> Result<()> {
    let user_id = match get_user_from_session(&session_token) {
        Some(id) => id,
        None => return Err(ApiError {
            code: 401,
            message: "Invalid session".to_string(),
        }),
    };
    
    // Verify password before disabling MFA
    let password_hash = PASSWORD_HASHES.with(|hashes| {
        hashes.borrow().get(&user_id)
    });
    
    match password_hash {
        Some(hash) => {
            if !verify_password(&password, &hash) {
                return Err(ApiError {
                    code: 401,
                    message: "Invalid password".to_string(),
                });
            }
        }
        None => return Err(ApiError {
            code: 500,
            message: "Password hash not found".to_string(),
        }),
    }
    
    MFA_SECRETS.with(|secrets| {
        secrets.borrow_mut().remove(&user_id);
    });
    
    Ok(())
}

#[update]
fn logout(session_token: String) -> Result<()> {
    SESSIONS.with(|sessions| {
        sessions.borrow_mut().remove(&session_token);
    });
    Ok(())
}

#[update]
fn change_password(session_token: String, current_password: String, new_password: String) -> Result<()> {
    // Validate session
    let user_id = match get_user_from_session(&session_token) {
        Some(id) => id,
        None => return Err(ApiError {
            code: 401,
            message: "Invalid session".to_string(),
        }),
    };

    // Validate new password strength
    if let Err(msg) = validate_password_strength(&new_password) {
        return Err(ApiError {
            code: 400,
            message: msg,
        });
    }

    // Verify current password
    let current_hash = PASSWORD_HASHES.with(|hashes| {
        hashes.borrow().get(&user_id)
    });

    match current_hash {
        Some(hash) => {
            if !verify_password(&current_password, &hash) {
                return Err(ApiError {
                    code: 401,
                    message: "Current password is incorrect".to_string(),
                });
            }
        }
        None => return Err(ApiError {
            code: 500,
            message: "Password hash not found".to_string(),
        }),
    }

    // Update password
    let new_hash = hash_password(&new_password);
    PASSWORD_HASHES.with(|hashes| {
        hashes.borrow_mut().insert(user_id.clone(), new_hash);
    });

    // Invalidate all sessions for this user (force re-login)
    invalidate_user_sessions(&user_id);

    Ok(())
}

#[update]
fn request_password_reset(email: String) -> Result<String> {
    let user_id = generate_user_id(&email);
    
    // Check if user exists
    if !USERS.with(|users| users.borrow().contains_key(&user_id)) {
        // Don't reveal if user exists or not for security
        return Ok("If the email exists, a reset link will be sent".to_string());
    }

    // Clean up any existing reset tokens for this user
    cleanup_expired_reset_tokens(&user_id);
    
    let reset_token = generate_reset_token(&user_id);
    let reset_data = PasswordResetToken {
        user_id: user_id.clone(),
        token: reset_token.clone(),
        expires_at: time() + PASSWORD_RESET_DURATION,
        used: false,
    };
    
    PASSWORD_RESET_TOKENS.with(|tokens| {
        tokens.borrow_mut().insert(reset_token.clone(), reset_data);
    });

    // In a real implementation, you would send an email here
    Ok(reset_token) // Return token for testing purposes
}

#[update]
fn reset_password(reset_token: String, new_password: String) -> Result<()> {
    // Validate new password strength
    if let Err(msg) = validate_password_strength(&new_password) {
        return Err(ApiError {
            code: 400,
            message: msg,
        });
    }

    let reset_data = PASSWORD_RESET_TOKENS.with(|tokens| {
        tokens.borrow().get(&reset_token)
    });

    let mut reset_data = match reset_data {
        Some(data) => data,
        None => return Err(ApiError {
            code: 400,
            message: "Invalid or expired reset token".to_string(),
        }),
    };
    
    // Check if token is expired or already used
    if reset_data.expires_at < time() || reset_data.used {
        return Err(ApiError {
            code: 400,
            message: "Reset token has expired or already been used".to_string(),
        });
    }
    
    let user_id = reset_data.user_id.clone();

    // Update password
    let new_hash = hash_password(&new_password);
    PASSWORD_HASHES.with(|hashes| {
        hashes.borrow_mut().insert(user_id.clone(), new_hash);
    });

    // Mark token as used instead of removing it (for audit trail)
    reset_data.used = true;
    PASSWORD_RESET_TOKENS.with(|tokens| {
        tokens.borrow_mut().insert(reset_token, reset_data);
    });

    // Invalidate all sessions for this user
    invalidate_user_sessions(&user_id);

    Ok(())
}

#[update]
fn extend_session(session_token: String) -> Result<String> {
    let mut session = match SESSIONS.with(|sessions| sessions.borrow().get(&session_token)) {
        Some(session) => session,
        None => return Err(ApiError {
            code: 401,
            message: "Invalid session".to_string(),
        }),
    };
    
    // Check if session is still valid
    if session.expires_at < time() {
        SESSIONS.with(|sessions| {
            sessions.borrow_mut().remove(&session_token);
        });
        return Err(ApiError {
            code: 401,
            message: "Session has expired".to_string(),
        });
    }
    
    // Extend session
    session.expires_at = time() + SESSION_DURATION;
    session.last_activity = time();
    
    SESSIONS.with(|sessions| {
        sessions.borrow_mut().insert(session_token.clone(), session);
    });
    
    Ok(session_token)
}

#[query]
fn get_user_sessions(session_token: String) -> Result<Vec<Session>> {
    let user_id = match get_user_from_session(&session_token) {
        Some(id) => id,
        None => return Err(ApiError {
            code: 401,
            message: "Invalid session".to_string(),
        }),
    };
    
    let user_sessions: Vec<Session> = SESSIONS.with(|sessions| {
        sessions
            .borrow()
            .iter()
            .filter(|(_, session)| session.user_id == user_id)
            .map(|(_, session)| session)
            .collect()
    });
    
    Ok(user_sessions)
}

#[update]
fn revoke_session(session_token: String, target_session_token: String) -> Result<()> {
    let user_id = match get_user_from_session(&session_token) {
        Some(id) => id,
        None => return Err(ApiError {
            code: 401,
            message: "Invalid session".to_string(),
        }),
    };
    
    // Verify the target session belongs to the same user
    let target_session = SESSIONS.with(|sessions| {
        sessions.borrow().get(&target_session_token)
    });
    
    match target_session {
        Some(session) if session.user_id == user_id => {
            SESSIONS.with(|sessions| {
                sessions.borrow_mut().remove(&target_session_token);
            });
            Ok(())
        }
        _ => Err(ApiError {
            code: 403,
            message: "Cannot revoke session".to_string(),
        }),
    }
}

#[query]
fn get_current_user(session_token: String) -> Result<User> {
    let user_id = match get_user_from_session(&session_token) {
        Some(id) => id,
        None => return Err(ApiError {
            code: 401,
            message: "Invalid or expired session".to_string(),
        }),
    };

    // Update last activity
    update_session_activity(&session_token);

    match USERS.with(|users| users.borrow().get(&user_id)) {
        Some(user) => Ok(user),
        None => Err(ApiError {
            code: 404,
            message: "User not found".to_string(),
        }),
    }
}

#[query]
fn validate_session(session_token: String) -> bool {
    get_user_from_session(&session_token).is_some()
}

#[update]
fn cleanup_expired_sessions_all() -> u32 {
    let current_time = time();
    let mut expired_count = 0;

    SESSIONS.with(|sessions| {
        let expired_tokens: Vec<String> = sessions
            .borrow()
            .iter()
            .filter(|(_, session)| session.expires_at < current_time)
            .map(|(token, _)| token)
            .collect();

        expired_count = expired_tokens.len() as u32;
        
        for token in expired_tokens {
            sessions.borrow_mut().remove(&token);
        }
    });

    expired_count
}

// Helper functions
fn generate_user_id(email: &str) -> String {
    format!("user_{}", email.replace("@", "_").replace(".", "_"))
}

fn generate_session_token(user_id: &str) -> String {
    format!("session_{}_{}", user_id, time())
}

fn generate_reset_token() -> String {
fn generate_reset_token(user_id: &str) -> String {
    format!("reset_{}_{}_{}", user_id, time(), ic_cdk::api::id())
}

fn generate_mfa_secret() -> String {
    // Generate a base32 secret for TOTP
    format!("MFASECRET{}{}", time(), ic_cdk::api::id())
}

fn generate_backup_codes() -> Vec<String> {
    // Generate 10 backup codes
    (0..10).map(|i| format!("BACKUP{}{}{}", time(), i, ic_cdk::api::id())).collect()
}

fn verify_mfa_code(secret: &str, code: &str) -> bool {
    // Simplified TOTP verification - in production, use proper TOTP library
    let time_step = time() / (30 * 1_000_000_000); // 30-second time steps
    let expected_code = format!("{:06}", (secret.len() + time_step as usize) % 1000000);
    code == expected_code
}

fn is_account_locked(user_id: &str) -> bool {
    FAILED_LOGIN_ATTEMPTS.with(|attempts| {
        attempts.borrow().get(user_id).unwrap_or(0) >= MAX_FAILED_ATTEMPTS
    })
}

fn increment_failed_attempts(user_id: &str) {
    FAILED_LOGIN_ATTEMPTS.with(|attempts| {
        let current = attempts.borrow().get(user_id).unwrap_or(0);
        attempts.borrow_mut().insert(user_id.to_string(), current + 1);
    });
}

fn reset_failed_attempts(user_id: &str) {
    FAILED_LOGIN_ATTEMPTS.with(|attempts| {
        attempts.borrow_mut().remove(user_id);
    });
}

fn cleanup_expired_reset_tokens(user_id: &str) {
    let current_time = time();
    
    PASSWORD_RESET_TOKENS.with(|tokens| {
        let expired_tokens: Vec<String> = tokens
            .borrow()
            .iter()
            .filter(|(_, token_data)| {
                token_data.user_id == user_id && 
                (token_data.expires_at < current_time || token_data.used)
            })
            .map(|(token, _)| token)
            .collect();

        for token in expired_tokens {
            tokens.borrow_mut().remove(&token);
        }
    });
}

fn hash_password(password: &str) -> PasswordHash {
    // Enhanced hash implementation with stronger security
    let salt = format!("salt_{}", time());
    let iterations = 100000; // Increased iterations for better security
    let algorithm = "PBKDF2-SHA256".to_string();
    
    // Simulate PBKDF2 (in production, use proper crypto library)
    let mut combined = format!("{}{}", password, salt);
    for _ in 0..iterations {
        combined = format!("{:x}", combined.as_bytes().iter().fold(0u64, |acc, &b| acc.wrapping_mul(31).wrapping_add(b as u64)));
    }
    
    PasswordHash {
        hash: combined,
        salt,
        iterations,
        algorithm,
    }
}

fn verify_password(password: &str, stored_hash: &PasswordHash) -> bool {
    // Recreate hash with same parameters
    let mut combined = format!("{}{}", password, stored_hash.salt);
    for _ in 0..stored_hash.iterations {
        combined = format!("{:x}", combined.as_bytes().iter().fold(0u64, |acc, &b| acc.wrapping_mul(31).wrapping_add(b as u64)));
    }
    let computed_hash = combined;
    computed_hash == stored_hash.hash
}

fn is_valid_email(email: &str) -> bool {
    email.contains("@") && email.contains(".") && email.len() > 5
}

fn validate_password_strength(password: &str) -> std::result::Result<(), String> {
    if password.len() < 8 {
        return Err("Password must be at least 8 characters long".to_string());
    }
    
    let has_upper = password.chars().any(|c| c.is_uppercase());
    let has_lower = password.chars().any(|c| c.is_lowercase());
    let has_digit = password.chars().any(|c| c.is_numeric());
    
    if !has_upper || !has_lower || !has_digit {
        return Err("Password must contain uppercase, lowercase, and numeric characters".to_string());
    }
    
    Ok(())
}

fn get_user_from_session(session_token: &str) -> Option<String> {
    let current_time = time();
    
    SESSIONS.with(|sessions| {
        if let Some(session) = sessions.borrow().get(session_token) {
            if session.expires_at > current_time {
                Some(session.user_id.clone())
            } else {
                // Remove expired session
                sessions.borrow_mut().remove(session_token);
                None
            }
        } else {
            None
        }
    })
}

fn update_session_activity(session_token: &str) {
    SESSIONS.with(|sessions| {
        if let Some(mut session) = sessions.borrow().get(session_token) {
            session.last_activity = time();
            sessions.borrow_mut().insert(session_token.to_string(), session);
        }
    });
}

fn cleanup_expired_sessions(user_id: &str) {
    let current_time = time();
    
    SESSIONS.with(|sessions| {
        let expired_tokens: Vec<String> = sessions
            .borrow()
            .iter()
            .filter(|(_, session)| {
                session.user_id == user_id && session.expires_at < current_time
            })
            .map(|(token, _)| token)
            .collect();

        for token in expired_tokens {
            sessions.borrow_mut().remove(&token);
        }
    });
}

fn invalidate_user_sessions(user_id: &str) {
    SESSIONS.with(|sessions| {
        let user_tokens: Vec<String> = sessions
            .borrow()
            .iter()
            .filter(|(_, session)| session.user_id == user_id)
            .map(|(token, _)| token)
            .collect();

        for token in user_tokens {
            sessions.borrow_mut().remove(&token);
        }
    });
}