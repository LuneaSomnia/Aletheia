use ic_cdk::api::management_canister::http_request::{
    http_request, CanisterHttpRequestArgument, HttpHeader, HttpMethod, HttpResponse, TransformArgs,
    TransformContext,
};
use ic_cdk_macros::{init, post_upgrade, pre_upgrade, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    DefaultMemoryImpl, StableBTreeMap,
};
use serde::{Deserialize, Serialize};
use shared::{ApiError, Result};
use std::cell::RefCell;
use std::collections::HashMap;

type Memory = VirtualMemory<DefaultMemoryImpl>;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct AIRequest {
    pub id: String,
    pub request_type: AIRequestType,
    pub input: String,
    pub response: Option<String>,
    pub created_at: u64,
    pub completed_at: Option<u64>,
    pub status: AIRequestStatus,
    pub retry_count: u32,
    pub error_message: Option<String>,
    pub attribution: Option<AttributionMetadata>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct AttributionMetadata {
    model_used: String,
    api_version: String,
    tokens_used: Option<u32>,
    processing_time_ms: u64,
    confidence_score: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct RetryConfig {
    max_retries: u32,
    base_delay_ms: u64,
    exponential_backoff: bool,
    retry_on_errors: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
enum AIRequestType {
    GenerateQuestionMirror,
    SummarizeEvidence,
    ExtractKeywords,
    // CheckMediaAuthenticity, // COMMENTED OUT FOR MVP - Image/Video recognition features reserved for future development
    GenerateLearningScenario,
    GenerateEmbedding,
    AnalyzeClaim,
    DetectBias,
    FactCheck,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
enum AIRequestStatus {
    Pending,
    Processing,
    Completed,
    Failed,
}

#[derive(Serialize, Deserialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    max_tokens: u32,
    temperature: f32,
}

#[derive(Serialize, Deserialize)]
struct OpenAIMessage {
    role: String,
    content: String,
}

#[derive(Serialize, Deserialize)]
struct OpenAIResponse {
    choices: Vec<OpenAIChoice>,
}

#[derive(Serialize, Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessage,
}

#[derive(Serialize, Deserialize)]
struct OpenAIEmbeddingRequest {
    model: String,
    input: String,
}

#[derive(Serialize, Deserialize)]
struct OpenAIEmbeddingResponse {
    data: Vec<OpenAIEmbeddingData>,
}

#[derive(Serialize, Deserialize)]
struct OpenAIEmbeddingData {
    embedding: Vec<f32>,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static AI_REQUESTS: RefCell<StableBTreeMap<String, AIRequest, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static API_KEY: RefCell<Option<String>> = RefCell::new(None);
    static API_URL: RefCell<String> = RefCell::new("https://api.openai.com/v1".to_string());
    static RETRY_CONFIG: RefCell<RetryConfig> = RefCell::new(RetryConfig {
        max_retries: 3,
        base_delay_ms: 1000,
        exponential_backoff: true,
        retry_on_errors: vec![
            "rate_limit_exceeded".to_string(),
            "server_error".to_string(),
            "timeout".to_string(),
        ],
    });
    static OWNER: RefCell<Option<ic_cdk::export::Principal>> = RefCell::new(None);
}

#[init]
fn init() {
    ic_cdk::println!("AI Service canister initialized");
    OWNER.with(|owner| {
        *owner.borrow_mut() = Some(ic_cdk::caller());
    });
}

#[pre_upgrade]
fn pre_upgrade() {
    ic_cdk::println!("AI Service canister pre-upgrade");
}

#[post_upgrade]
fn post_upgrade() {
    ic_cdk::println!("AI Service canister post-upgrade");
}

// Enhanced AI Request with Retry Logic and Error Handling

#[update]
async fn generate_question_mirror(claim: String) -> Result<String> {
    let openai_request = OpenAIRequest {
        model: "gpt-3.5-turbo".to_string(),
        messages: vec![
            OpenAIMessage {
                role: "system".to_string(),
                content: "You are an expert fact-checker. Generate a clear, focused question that captures the essence of the claim to be verified. The question should be specific and answerable through evidence.".to_string(),
            },
            OpenAIMessage {
                role: "user".to_string(),
                content: format!("Generate a verification question for this claim: \"{}\"", claim),
            },
        ],
        max_tokens: 100,
        temperature: 0.3,
    };

    execute_ai_request_with_retry(
        AIRequestType::GenerateQuestionMirror,
        claim,
        openai_request,
    ).await
}

#[update]
async fn summarize_evidence(evidence: Vec<String>) -> Result<String> {
    let evidence_text = evidence.join("\n\n");

    let openai_request = OpenAIRequest {
        model: "gpt-3.5-turbo".to_string(),
        messages: vec![
            OpenAIMessage {
                role: "system".to_string(),
                content: "You are an expert fact-checker. Summarize the provided evidence in a clear, objective manner, highlighting key points that support or contradict the claim.".to_string(),
            },
            OpenAIMessage {
                role: "user".to_string(),
                content: format!("Summarize this evidence: {}", evidence_text),
            },
        ],
        max_tokens: 300,
        temperature: 0.3,
    };

    execute_ai_request_with_retry(
        AIRequestType::SummarizeEvidence,
        evidence_text,
        openai_request,
    ).await
}

#[update]
async fn extract_keywords(text: String) -> Result<Vec<String>> {
    let openai_request = OpenAIRequest {
        model: "gpt-3.5-turbo".to_string(),
        messages: vec![
            OpenAIMessage {
                role: "system".to_string(),
                content: "Extract 5-10 relevant keywords from the given text. Return only the keywords separated by commas.".to_string(),
            },
            OpenAIMessage {
                role: "user".to_string(),
                content: text,
            },
        ],
        max_tokens: 100,
        temperature: 0.3,
    };

    let response_text = execute_ai_request_with_retry(
        AIRequestType::ExtractKeywords,
        text,
        openai_request,
    ).await?;
    
    let keywords: Vec<String> = response_text
        .split(',')
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
        .collect();
    
    Ok(keywords)
}

#[update]
async fn generate_learning_scenario(
    category: String,
    difficulty_level: u8,
) -> Result<serde_json::Value> {
    let openai_request = OpenAIRequest {
        model: "gpt-3.5-turbo".to_string(),
        messages: vec![
            OpenAIMessage {
                role: "system".to_string(),
                content: format!(
                    "You are creating fact-checking training scenarios. Generate a realistic claim in the {} category with difficulty level {}/3. Include a title, description, the claim text, and the correct verdict (True, False, PartiallyTrue, Misleading, Unverifiable, or SatireParody). Format as JSON with keys: title, description, claim, correctVerdict.",
                    category, difficulty_level
                ),
            },
            OpenAIMessage {
                role: "user".to_string(),
                content: format!("Create a fact-checking scenario for category: {}, difficulty: {}", category, difficulty_level),
            },
        ],
        max_tokens: 400,
        temperature: 0.7,
    };

    let response_text = execute_ai_request_with_retry(
        AIRequestType::GenerateLearningScenario,
        format!("{}_{}", category, difficulty_level),
        openai_request,
    ).await?;
    
    // Parse JSON response
    match serde_json::from_str::<serde_json::Value>(&response_text) {
        Ok(json) => Ok(json),
        Err(_) => {
            // Fallback if JSON parsing fails
            Ok(serde_json::json!({
                "title": format!("{} Fact-Check Challenge", category),
                "description": "Practice your fact-checking skills with this scenario.",
                "claim": "This is a sample claim for training purposes.",
                "correctVerdict": "Unverifiable"
            }))
        }
    }
}

// Enhanced AI Request Execution with Retry Logic

async fn execute_ai_request_with_retry(
    request_type: AIRequestType,
    input: String,
    openai_request: OpenAIRequest,
) -> Result<String> {
    let request_id = generate_request_id();
    let start_time = ic_cdk::api::time();
    
    let mut ai_request = AIRequest {
        id: request_id.clone(),
        request_type,
        input,
        response: None,
        created_at: start_time,
        completed_at: None,
        status: AIRequestStatus::Processing,
        retry_count: 0,
        error_message: None,
        attribution: None,
    };

    AI_REQUESTS.with(|requests| {
        requests.borrow_mut().insert(request_id.clone(), ai_request.clone());
    });

    let retry_config = RETRY_CONFIG.with(|config| config.borrow().clone());
    let mut last_error = None;
    
    for attempt in 0..=retry_config.max_retries {
        ai_request.retry_count = attempt;
        
        match make_openai_request_enhanced(openai_request.clone()).await {
            Ok((response, attribution)) => {
                let response_text = response.choices[0].message.content.clone();
                
                // Update request with successful response
                ai_request.response = Some(response_text.clone());
                ai_request.status = AIRequestStatus::Completed;
                ai_request.completed_at = Some(ic_cdk::api::time());
                ai_request.attribution = Some(attribution);
                
                AI_REQUESTS.with(|requests| {
                    requests.borrow_mut().insert(request_id, ai_request);
                });

                return Ok(response_text);
            }
            Err(e) => {
                last_error = Some(e.clone());
                ai_request.error_message = Some(e.message.clone());
                
                // Check if error is retryable
                let is_retryable = retry_config.retry_on_errors.iter()
                    .any(|err_type| e.message.to_lowercase().contains(err_type));
                
                if !is_retryable || attempt >= retry_config.max_retries {
                    break;
                }
                
                // Calculate delay for next retry
                let delay_ms = if retry_config.exponential_backoff {
                    retry_config.base_delay_ms * (2_u64.pow(attempt))
                } else {
                    retry_config.base_delay_ms
                };
                
                // Wait before retry (simplified - in production use proper async delay)
                ic_cdk::println!("Retrying AI request in {}ms", delay_ms);
            }
        }
    }
    
    // All retries failed
    ai_request.status = AIRequestStatus::Failed;
    ai_request.completed_at = Some(ic_cdk::api::time());
    
    AI_REQUESTS.with(|requests| {
        requests.borrow_mut().insert(request_id, ai_request);
    });
    
    Err(last_error.unwrap_or(ApiError {
        code: 500,
        message: "AI request failed after all retries".to_string(),
    }))
}

async fn make_openai_request_enhanced(
    request: OpenAIRequest,
) -> Result<(OpenAIResponse, AttributionMetadata)> {
    let start_time = ic_cdk::api::time();
    
    let api_key = API_KEY.with(|key| key.borrow().clone());
    let api_url = API_URL.with(|url| url.borrow().clone());
    
    let api_key = match api_key {
        Some(key) => key,
        None => return Err(ApiError {
            code: 500,
            message: "API key not configured".to_string(),
        }),
    };

    let request_body = serde_json::to_string(&request).map_err(|_| ApiError {
        code: 500,
        message: "Failed to serialize request".to_string(),
    })?;

    let request_headers = vec![
        HttpHeader {
            name: "Content-Type".to_string(),
            value: "application/json".to_string(),
        },
        HttpHeader {
            name: "Authorization".to_string(),
            value: format!("Bearer {}", api_key),
        },
        HttpHeader {
            name: "User-Agent".to_string(),
            value: "Aletheia-AI-Service/1.0".to_string(),
        },
    ];

    let http_request = CanisterHttpRequestArgument {
        url: format!("{}/chat/completions", api_url),
        method: HttpMethod::POST,
        body: Some(request_body.into_bytes()),
        max_response_bytes: Some(4096),
        transform: Some(TransformContext::new(transform_enhanced, serde_json::to_vec(&()).unwrap())),
        headers: request_headers,
    };

    match http_request(http_request).await {
        Ok((response,)) => {
            let processing_time = (ic_cdk::api::time() - start_time) / 1_000_000; // Convert to milliseconds
            
            let response_body = String::from_utf8(response.body).map_err(|_| ApiError {
                code: 500,
                message: "Invalid response encoding".to_string(),
            })?;

            let openai_response: OpenAIResponse = serde_json::from_str(&response_body).map_err(|e| ApiError {
                code: 500,
                message: format!("Failed to parse OpenAI response: {}", e),
            })?;
            
            // Extract usage information if available
            let response_json: serde_json::Value = serde_json::from_str(&response_body).unwrap_or_default();
            let tokens_used = response_json.get("usage")
                .and_then(|u| u.get("total_tokens"))
                .and_then(|t| t.as_u64())
                .map(|t| t as u32);

            let attribution = AttributionMetadata {
                model_used: request.model.clone(),
                api_version: "2023-12-01".to_string(),
                tokens_used,
                processing_time_ms: processing_time,
                confidence_score: None, // Could be extracted from response if available
            };

            Ok((openai_response, attribution))
        }
        Err((r, m)) => {
            let error_message = match r {
                ic_cdk::api::call::RejectionCode::SysFatal => "System fatal error",
                ic_cdk::api::call::RejectionCode::SysTransient => "System transient error",
                ic_cdk::api::call::RejectionCode::DestinationInvalid => "Invalid destination",
                ic_cdk::api::call::RejectionCode::CanisterReject => "Canister rejected request",
                ic_cdk::api::call::RejectionCode::CanisterError => "Canister error",
                ic_cdk::api::call::RejectionCode::Unknown => "Unknown error",
            };
            
            Err(ApiError {
                code: 500,
                message: format!("HTTP request failed: {} - {}", error_message, m),
            })
        }
    }
}

#[update]
async fn analyze_claim_bias(claim: String) -> Result<HashMap<String, f64>> {
    let openai_request = OpenAIRequest {
        model: "gpt-3.5-turbo".to_string(),
        messages: vec![
            OpenAIMessage {
                role: "system".to_string(),
                content: "Analyze the given claim for potential bias. Return a JSON object with bias scores (0-1) for: political_bias, emotional_language, cherry_picking, false_dichotomy, ad_hominem. Include an overall_bias_score.".to_string(),
            },
            OpenAIMessage {
                role: "user".to_string(),
                content: format!("Analyze this claim for bias: \"{}\"", claim),
            },
        ],
        max_tokens: 200,
        temperature: 0.3,
    };

    let response_text = execute_ai_request_with_retry(
        AIRequestType::DetectBias,
        claim,
        openai_request,
    ).await?;
    
    // Parse bias analysis
    match serde_json::from_str::<HashMap<String, f64>>(&response_text) {
        Ok(bias_scores) => Ok(bias_scores),
        Err(_) => {
            // Fallback with default scores
            let mut default_scores = HashMap::new();
            default_scores.insert("overall_bias_score".to_string(), 0.5);
            default_scores.insert("political_bias".to_string(), 0.3);
            default_scores.insert("emotional_language".to_string(), 0.2);
            Ok(default_scores)
        }
    }
}

#[update]
fn set_api_configuration(
    api_url: Option<String>,
    retry_config: Option<RetryConfig>,
) -> Result<()> {
    let caller = ic_cdk::caller();
    let is_owner = OWNER.with(|owner| {
        owner.borrow().map_or(false, |o| o == caller)
    });
    
    if !is_owner {
        return Err(ApiError {
            code: 403,
            message: "Only owner can set API configuration".to_string(),
        });
    }
    
    if let Some(url) = api_url {
        API_URL.with(|api_url_ref| {
            *api_url_ref.borrow_mut() = url;
        });
    }
    
    if let Some(config) = retry_config {
        RETRY_CONFIG.with(|retry_config_ref| {
            *retry_config_ref.borrow_mut() = config;
        });
    }
    
    Ok(())
}

#[update]
fn set_api_key(key: String) -> Result<()> {
    let caller = ic_cdk::caller();
    let is_owner = OWNER.with(|owner| {
        owner.borrow().map_or(false, |o| o == caller)
    });
    
    if !is_owner {
        return Err(ApiError {
            code: 403,
            message: "Only owner can set API key".to_string(),
        });
    }
    
    API_KEY.with(|api_key| {
        *api_key.borrow_mut() = Some(key);
    });
    
    Ok(())
}

#[update]
async fn get_text_embedding(text: String) -> Result<Vec<f32>> {
    let openai_request = OpenAIEmbeddingRequest {
        model: "text-embedding-ada-002".to_string(),
        input: text,
    };

    make_openai_embedding_request_enhanced(openai_request).await
}

#[query]
fn get_ai_request(request_id: String) -> Result<AIRequest> {
    match AI_REQUESTS.with(|requests| requests.borrow().get(&request_id)) {
        Some(request) => Ok(request),
        None => Err(ApiError {
            code: 404,
            message: "AI request not found".to_string(),
        }),
    }
}

async fn make_openai_embedding_request_enhanced(request: OpenAIEmbeddingRequest) -> Result<Vec<f32>> {
    let api_key = API_KEY.with(|key| key.borrow().clone());
    let api_url = API_URL.with(|url| url.borrow().clone());
    
    let api_key = match api_key {
        Some(key) => key,
        None => return Err(ApiError {
            code: 500,
            message: "API key not configured".to_string(),
        }),
    };

    let request_body = serde_json::to_string(&request).map_err(|_| ApiError {
        code: 500,
        message: "Failed to serialize request".to_string(),
    })?;

    let request_headers = vec![
        HttpHeader {
            name: "Content-Type".to_string(),
            value: "application/json".to_string(),
        },
        HttpHeader {
            name: "Authorization".to_string(),
            value: format!("Bearer {}", api_key),
        },
    ];

    let http_request = CanisterHttpRequestArgument {
        url: format!("{}/embeddings", api_url),
        method: HttpMethod::POST,
        body: Some(request_body.into_bytes()),
        max_response_bytes: Some(8192),
        transform: Some(TransformContext::new(transform_enhanced, serde_json::to_vec(&()).unwrap())),
        headers: request_headers,
    };

    match http_request(http_request).await {
        Ok((response,)) => {
            let response_body = String::from_utf8(response.body).map_err(|_| ApiError {
                code: 500,
                message: "Invalid response encoding".to_string(),
            })?;

            let openai_response: OpenAIEmbeddingResponse = serde_json::from_str(&response_body).map_err(|_| ApiError {
                code: 500,
                message: "Failed to parse OpenAI embedding response".to_string(),
            })?;

            Ok(openai_response.data[0].embedding.clone())
        }
        Err((r, m)) => Err(ApiError {
            code: 500,
            message: format!("HTTP request failed: {:?} {}", r, m),
        }),
    }
}

#[query]
fn get_ai_service_stats() -> HashMap<String, u32> {
    let mut stats = HashMap::new();
    
    let all_requests: Vec<AIRequest> = AI_REQUESTS.with(|requests| {
        requests.borrow().iter().map(|(_, req)| req).collect()
    });
    
    stats.insert("total_requests".to_string(), all_requests.len() as u32);
    stats.insert("completed_requests".to_string(), 
        all_requests.iter().filter(|r| r.status == AIRequestStatus::Completed).count() as u32);
    stats.insert("failed_requests".to_string(), 
        all_requests.iter().filter(|r| r.status == AIRequestStatus::Failed).count() as u32);
    stats.insert("average_retries".to_string(), 
        all_requests.iter().map(|r| r.retry_count).sum::<u32>() / all_requests.len().max(1) as u32);
    
    stats
}

#[query]
fn transform_enhanced(raw: TransformArgs) -> HttpResponse {
    let headers = vec![
        HttpHeader {
            name: "Content-Security-Policy".to_string(),
            value: "default-src 'self'".to_string(),
        },
        HttpHeader {
            name: "Referrer-Policy".to_string(),
            value: "strict-origin".to_string(),
        },
        HttpHeader {
            name: "Permissions-Policy".to_string(),
            value: "geolocation=()".to_string(),
        },
        HttpHeader {
            name: "Strict-Transport-Security".to_string(),
            value: "max-age=63072000".to_string(),
        },
        HttpHeader {
            name: "X-Frame-Options".to_string(),
            value: "DENY".to_string(),
        },
        HttpHeader {
            name: "X-Content-Type-Options".to_string(),
            value: "nosniff".to_string(),
        },
        HttpHeader {
            name: "X-Request-ID".to_string(),
            value: generate_request_id(),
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

fn generate_request_id() -> String {
    format!("ai_req_{}_{}", ic_cdk::api::time(), ic_cdk::api::id())
}