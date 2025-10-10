use ic_cdk::api::management_canister::http_request::{
    http_request, CanisterHttpRequestArgument, HttpHeader, HttpMethod, HttpResponse, TransformArgs,
    TransformContext,
};
use ic_cdk::api::time;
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
struct IPFSUpload {
    pub id: String,
    pub cid: String,
    pub filename: String,
    pub size: u64,
    pub content_type: String,
    pub uploaded_by: String,
    pub created_at: u64,
    pub pinned: bool,
    pub pin_status: PinStatus,
    pub version: u32,
    pub parent_cid: Option<String>,
    pub claim_id: Option<String>,
    pub metadata: HashMap<String, String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
enum PinStatus {
    Pending,
    Pinned,
    Failed,
    Unpinned,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct CIDVersion {
    cid: String,
    version: u32,
    created_at: u64,
    changes: Vec<String>,
    parent_version: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct LargeFileChunk {
    chunk_id: String,
    file_id: String,
    chunk_index: u32,
    total_chunks: u32,
    cid: String,
    size: u64,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static IPFS_UPLOADS: RefCell<StableBTreeMap<String, IPFSUpload, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static CID_VERSIONS: RefCell<StableBTreeMap<String, Vec<CIDVersion>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static CLAIM_CID_MAPPING: RefCell<StableBTreeMap<String, Vec<String>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );

    static LARGE_FILE_CHUNKS: RefCell<StableBTreeMap<String, Vec<LargeFileChunk>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))),
        )
    );
    static IPFS_API_KEY: RefCell<Option<String>> = RefCell::new(None);
    static IPFS_GATEWAY_URL: RefCell<String> = RefCell::new("https://gateway.pinata.cloud".to_string());
    static OWNER: RefCell<Option<ic_cdk::export::Principal>> = RefCell::new(None);
}

const MAX_SINGLE_UPLOAD_SIZE: u64 = 10 * 1024 * 1024; // 10MB
const CHUNK_SIZE: u64 = 1024 * 1024; // 1MB chunks

#[init]
fn init() {
    ic_cdk::println!("IPFS Adapter canister initialized");
    OWNER.with(|owner| {
        *owner.borrow_mut() = Some(ic_cdk::caller());
    });
}

#[pre_upgrade]
fn pre_upgrade() {
    ic_cdk::println!("IPFS Adapter canister pre-upgrade");
}

#[post_upgrade]
fn post_upgrade() {
    ic_cdk::println!("IPFS Adapter canister post-upgrade");
}

// Enhanced Upload with Full Pinning Flow
// COMMENTED OUT FOR MVP - IPFS storage features reserved for future development
// All media storage will be handled on-canister for the MVP stage

/*
#[update]
fn set_ipfs_api_key(key: String) -> Result<()> {
    let caller = ic_cdk::caller();
    let is_owner = OWNER.with(|owner| {
        owner.borrow().map_or(false, |o| o == caller)
    });
    
    if !is_owner {
        return Err(ApiError {
            code: 403,
            message: "Only owner can set IPFS API key".to_string(),
        });
    }
    
    IPFS_API_KEY.with(|key_ref| {
        *key_ref.borrow_mut() = Some(key);
    });
    
    Ok(())
}

#[update]
async fn upload_to_ipfs_with_pinning(
    filename: String,
    content: Vec<u8>,
    content_type: String,
    claim_id: Option<String>,
    metadata: Option<HashMap<String, String>>,
) -> Result<IPFSUpload> {
    let content_size = content.len() as u64;
    
    // Handle large files differently
    if content_size > MAX_SINGLE_UPLOAD_SIZE {
        return upload_large_file(filename, content, content_type, claim_id, metadata).await;
    }
    
    let api_key = IPFS_API_KEY.with(|key| key.borrow().clone());
    
    let api_key = match api_key {
        Some(key) => key,
        None => return Err(ApiError {
            code: 500,
            message: "IPFS API key not configured".to_string(),
        }),
    };

    let upload_id = generate_upload_id();
    let caller = ic_cdk::caller();

    // Create multipart form data for IPFS upload
    let boundary = "----WebKitFormBoundary7MA4YWxkTrZu0gW";
    let mut body = Vec::new();
    
    // Add file content
    body.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
    body.extend_from_slice(format!("Content-Disposition: form-data; name=\"file\"; filename=\"{}\"\r\n", filename).as_bytes());
    body.extend_from_slice(format!("Content-Type: {}\r\n\r\n", content_type).as_bytes());
    body.extend_from_slice(&content);
    body.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());

    let request_headers = vec![
        HttpHeader {
            name: "Content-Type".to_string(),
            value: format!("multipart/form-data; boundary={}", boundary),
        },
        HttpHeader {
            name: "Authorization".to_string(),
            value: format!("Bearer {}", api_key),
        },
    ];

    let http_request = CanisterHttpRequestArgument {
        url: "https://api.pinata.cloud/pinning/pinFileToIPFS".to_string(),
        method: HttpMethod::POST,
        body: Some(body),
        max_response_bytes: Some(4096),
        transform: Some(TransformContext::new(transform, serde_json::to_vec(&()).unwrap())),
        headers: request_headers,
    };

    match http_request(http_request).await {
        Ok((response,)) => {
            let response_body = String::from_utf8(response.body).map_err(|_| ApiError {
                code: 500,
                message: "Invalid response encoding".to_string(),
            })?;

            let ipfs_response: serde_json::Value = serde_json::from_str(&response_body).map_err(|_| ApiError {
                code: 500,
                message: "Failed to parse IPFS response".to_string(),
            })?;

            let cid = ipfs_response["IpfsHash"].as_str().ok_or(ApiError {
                code: 500,
                message: "IPFS hash not found in response".to_string(),
            })?;

            // Verify pinning status
            let pin_status = verify_pin_status(cid).await.unwrap_or(PinStatus::Pending);

            let upload = IPFSUpload {
                id: upload_id.clone(),
                cid: cid.to_string(),
                filename,
                size: content_size,
                content_type,
                uploaded_by: caller.to_text(),
                created_at: time(),
                pinned: matches!(pin_status, PinStatus::Pinned),
                pin_status,
                version: 1,
                parent_cid: None,
                claim_id: claim_id.clone(),
                metadata: metadata.unwrap_or_default(),
            };

            IPFS_UPLOADS.with(|uploads| {
                uploads.borrow_mut().insert(upload_id, upload.clone());
            });

            // Create initial CID version
            let cid_version = CIDVersion {
                cid: cid.to_string(),
                version: 1,
                created_at: time(),
                changes: vec!["Initial upload".to_string()],
                parent_version: None,
            };
            
            CID_VERSIONS.with(|versions| {
                versions.borrow_mut().insert(cid.to_string(), vec![cid_version]);
            });
            
            // Link to claim if provided
            if let Some(claim_id) = claim_id {
                link_cid_to_claim(&claim_id, cid)?;
            }

            Ok(upload)
        }
        Err((r, m)) => Err(ApiError {
            code: 500,
            message: format!("IPFS upload failed: {:?} {}", r, m),
        }),
    }
}

// Large File Handling

async fn upload_large_file(
    filename: String,
    content: Vec<u8>,
    content_type: String,
    claim_id: Option<String>,
    metadata: Option<HashMap<String, String>>,
) -> Result<IPFSUpload> {
    let file_id = generate_upload_id();
    let total_size = content.len() as u64;
    let total_chunks = (total_size + CHUNK_SIZE - 1) / CHUNK_SIZE;
    
    let mut chunks = Vec::new();
    let mut chunk_cids = Vec::new();
    
    // Split file into chunks and upload each
    for chunk_index in 0..total_chunks {
        let start = (chunk_index * CHUNK_SIZE) as usize;
        let end = ((chunk_index + 1) * CHUNK_SIZE).min(total_size) as usize;
        let chunk_data = content[start..end].to_vec();
        
        let chunk_filename = format!("{}.chunk.{}", filename, chunk_index);
        
        // Upload chunk
        let chunk_upload = upload_to_ipfs_with_pinning(
            chunk_filename,
            chunk_data,
            content_type.clone(),
            None,
            None,
        ).await?;
        
        let chunk = LargeFileChunk {
            chunk_id: chunk_upload.id,
            file_id: file_id.clone(),
            chunk_index: chunk_index as u32,
            total_chunks: total_chunks as u32,
            cid: chunk_upload.cid.clone(),
            size: chunk_upload.size,
        };
        
        chunks.push(chunk);
        chunk_cids.push(chunk_upload.cid);
    }
    
    // Store chunk information
    LARGE_FILE_CHUNKS.with(|chunks_map| {
        chunks_map.borrow_mut().insert(file_id.clone(), chunks);
    });
    
    // Create manifest file with chunk CIDs
    let manifest = serde_json::json!({
        "filename": filename,
        "total_size": total_size,
        "content_type": content_type,
        "chunks": chunk_cids,
        "chunk_size": CHUNK_SIZE,
    });
    
    let manifest_upload = upload_to_ipfs_with_pinning(
        format!("{}.manifest", filename),
        manifest.to_string().into_bytes(),
        "application/json".to_string(),
        claim_id.clone(),
        metadata.clone(),
    ).await?;
    
    // Create main upload record pointing to manifest
    let upload = IPFSUpload {
        id: file_id,
        cid: manifest_upload.cid,
        filename,
        size: total_size,
        content_type,
        uploaded_by: ic_cdk::caller().to_text(),
        created_at: time(),
        pinned: manifest_upload.pinned,
        pin_status: manifest_upload.pin_status,
        version: 1,
        parent_cid: None,
        claim_id,
        metadata: metadata.unwrap_or_default(),
    };
    
    Ok(upload)
}

// CID Versioning and Claim History Linkage

#[update]
async fn create_cid_version(
    original_cid: String,
    new_content: Vec<u8>,
    changes: Vec<String>,
    claim_id: Option<String>,
) -> Result<CIDVersion> {
    // Get existing versions
    let existing_versions = CID_VERSIONS.with(|versions| {
        versions.borrow().get(&original_cid).unwrap_or_default()
    });
    
    let new_version_number = existing_versions.len() as u32 + 1;
    
    // Upload new version
    let upload = upload_to_ipfs_with_pinning(
        format!("version_{}", new_version_number),
        new_content,
        "application/octet-stream".to_string(),
        claim_id.clone(),
        None,
    ).await?;
    
    let new_version = CIDVersion {
        cid: upload.cid.clone(),
        version: new_version_number,
        created_at: time(),
        changes,
        parent_version: existing_versions.last().map(|v| v.version),
    };
    
    // Update version history
    CID_VERSIONS.with(|versions| {
        let mut versions_list = existing_versions;
        versions_list.push(new_version.clone());
        versions.borrow_mut().insert(original_cid, versions_list);
    });
    
    // Link to claim if provided
    if let Some(claim_id) = claim_id {
        link_cid_to_claim(&claim_id, &upload.cid)?;
    }
    
    Ok(new_version)
}

fn link_cid_to_claim(claim_id: &str, cid: &str) -> Result<()> {
    CLAIM_CID_MAPPING.with(|mapping| {
        let mut claim_cids = mapping.borrow().get(claim_id).unwrap_or_default();
        if !claim_cids.contains(&cid.to_string()) {
            claim_cids.push(cid.to_string());
            mapping.borrow_mut().insert(claim_id.to_string(), claim_cids);
        }
    });
    Ok(())
}

#[query]
fn get_claim_cids(claim_id: String) -> Vec<String> {
    CLAIM_CID_MAPPING.with(|mapping| {
        mapping.borrow().get(&claim_id).unwrap_or_default()
    })
}

#[query]
fn get_cid_versions(cid: String) -> Vec<CIDVersion> {
    CID_VERSIONS.with(|versions| {
        versions.borrow().get(&cid).unwrap_or_default()
    })
}

#[query]
fn get_cid_history(original_cid: String) -> Result<Vec<CIDVersion>> {
    let versions = get_cid_versions(original_cid);
    if versions.is_empty() {
        return Err(ApiError {
            code: 404,
            message: "No version history found for CID".to_string(),
        });
    }
    Ok(versions)
}

// Pin Status Verification

async fn verify_pin_status(cid: &str) -> Result<PinStatus> {
    let api_key = IPFS_API_KEY.with(|key| key.borrow().clone());
    
    let api_key = match api_key {
        Some(key) => key,
        None => return Ok(PinStatus::Pending),
    };

    let request_headers = vec![
        HttpHeader {
            name: "Authorization".to_string(),
            value: format!("Bearer {}", api_key),
        },
    ];

    let http_request = CanisterHttpRequestArgument {
        url: format!("https://api.pinata.cloud/pinning/pinJobs?ipfs_pin_hash={}", cid),
        method: HttpMethod::GET,
        body: None,
        max_response_bytes: Some(2048),
        transform: Some(TransformContext::new(transform, serde_json::to_vec(&()).unwrap())),
        headers: request_headers,
    };

    match http_request(http_request).await {
        Ok((response,)) => {
            let response_body = String::from_utf8(response.body).map_err(|_| ApiError {
                code: 500,
                message: "Invalid response encoding".to_string(),
            })?;

            let pin_response: serde_json::Value = serde_json::from_str(&response_body).map_err(|_| ApiError {
                code: 500,
                message: "Failed to parse pin status response".to_string(),
            })?;

            let status = pin_response["rows"][0]["status"].as_str().unwrap_or("pending");
            
            match status {
                "pinned" => Ok(PinStatus::Pinned),
                "failed" => Ok(PinStatus::Failed),
                "unpinned" => Ok(PinStatus::Unpinned),
                _ => Ok(PinStatus::Pending),
            }
        }
        Err(_) => Ok(PinStatus::Pending),
    }
}

#[update]
async fn update_pin_statuses() -> u32 {
    let mut updated_count = 0;
    
    let uploads_to_check: Vec<(String, IPFSUpload)> = IPFS_UPLOADS.with(|uploads| {
        uploads
            .borrow()
            .iter()
            .filter(|(_, upload)| matches!(upload.pin_status, PinStatus::Pending))
            .collect()
    });
    
    for (upload_id, mut upload) in uploads_to_check {
        if let Ok(new_status) = verify_pin_status(&upload.cid).await {
            if !matches!(new_status, PinStatus::Pending) {
                upload.pin_status = new_status.clone();
                upload.pinned = matches!(new_status, PinStatus::Pinned);
                
                IPFS_UPLOADS.with(|uploads| {
                    uploads.borrow_mut().insert(upload_id, upload);
                });
                
                updated_count += 1;
            }
        }
    }
    
    updated_count
}

// Large File Reconstruction

#[query]
fn get_large_file_chunks(file_id: String) -> Result<Vec<LargeFileChunk>> {
    match LARGE_FILE_CHUNKS.with(|chunks| chunks.borrow().get(&file_id)) {
        Some(chunks) => Ok(chunks),
        None => Err(ApiError {
            code: 404,
            message: "Large file chunks not found".to_string(),
        }),
    }
}

#[query]
fn get_file_download_url(cid: String) -> String {
    let gateway_url = IPFS_GATEWAY_URL.with(|url| url.borrow().clone());
    format!("{}/ipfs/{}", gateway_url, cid)
}

// Enhanced Upload Management

#[update]
async fn batch_upload_to_ipfs(
    files: Vec<(String, Vec<u8>, String)>, // (filename, content, content_type)
    claim_id: Option<String>,
) -> Result<Vec<IPFSUpload>> {
    let mut uploads = Vec::new();
    
    for (filename, content, content_type) in files {
        match upload_to_ipfs_with_pinning(
            filename,
            content,
            content_type,
            claim_id.clone(),
            None,
        ).await {
            Ok(upload) => uploads.push(upload),
            Err(_) => continue, // Skip failed uploads but continue with others
        }
    }
    
    Ok(uploads)
}

#[update]
fn set_ipfs_gateway_url(gateway_url: String) -> Result<()> {
    let caller = ic_cdk::caller();
    let is_owner = OWNER.with(|owner| {
        owner.borrow().map_or(false, |o| o == caller)
    });
    
    if !is_owner {
        return Err(ApiError {
            code: 403,
            message: "Only owner can set IPFS gateway URL".to_string(),
        });
    }
    
    IPFS_GATEWAY_URL.with(|url| {
        *url.borrow_mut() = gateway_url;
    });
    
    Ok(())
}

// Legacy function for backward compatibility
#[update]
async fn upload_to_ipfs(
    filename: String,
    content: Vec<u8>,
    content_type: String,
) -> Result<IPFSUpload> {
    upload_to_ipfs_with_pinning(filename, content, content_type, None, None).await
}

#[query]
fn get_upload(upload_id: String) -> Result<IPFSUpload> {
    match IPFS_UPLOADS.with(|uploads| uploads.borrow().get(&upload_id)) {
        Some(upload) => Ok(upload),
        None => Err(ApiError {
            code: 404,
            message: "Upload not found".to_string(),
        }),
    }
}
*/

// MVP VERSION - IPFS features disabled
// All functions below return appropriate error messages indicating the feature is under development

#[update]
fn set_ipfs_api_key(_key: String) -> Result<()> {
    Err(ApiError {
        code: 503,
        message: "IPFS features are currently under development for the MVP. Please use text-based claims only.".to_string(),
    })
}

#[update]
async fn upload_to_ipfs_with_pinning(
    _filename: String,
    _content: Vec<u8>,
    _content_type: String,
    _claim_id: Option<String>,
    _metadata: Option<HashMap<String, String>>,
) -> Result<IPFSUpload> {
    Err(ApiError {
        code: 503,
        message: "Media upload features are currently under development for the MVP. Please use text-based claims only.".to_string(),
    })
}

#[update]
async fn upload_to_ipfs(
    _filename: String,
    _content: Vec<u8>,
    _content_type: String,
) -> Result<IPFSUpload> {
    Err(ApiError {
        code: 503,
        message: "Media upload features are currently under development for the MVP. Please use text-based claims only.".to_string(),
    })
}

#[update]
async fn batch_upload_to_ipfs(
    _files: Vec<(String, Vec<u8>, String)>,
    _claim_id: Option<String>,
) -> Result<Vec<IPFSUpload>> {
    Err(ApiError {
        code: 503,
        message: "Media upload features are currently under development for the MVP. Please use text-based claims only.".to_string(),
    })
}

#[query]
fn get_upload(_upload_id: String) -> Result<IPFSUpload> {
    Err(ApiError {
        code: 503,
        message: "IPFS features are currently under development for the MVP.".to_string(),
    })
}

#[query]
fn get_large_file_chunks(_file_id: String) -> Result<Vec<LargeFileChunk>> {
    Err(ApiError {
        code: 503,
        message: "IPFS features are currently under development for the MVP.".to_string(),
    })
}

#[query]
fn get_file_download_url(_cid: String) -> String {
    "IPFS features are currently under development for the MVP.".to_string()
}

#[update]
fn set_ipfs_gateway_url(_gateway_url: String) -> Result<()> {
    Err(ApiError {
        code: 503,
        message: "IPFS features are currently under development for the MVP.".to_string(),
    })
}

#[query]
fn get_user_uploads(_user_id: String) -> Vec<IPFSUpload> {
    // Return empty vector for MVP - IPFS features disabled
    vec![]
}

#[query]
fn get_uploads_by_claim(_claim_id: String) -> Vec<IPFSUpload> {
    // Return empty vector for MVP - IPFS features disabled
    vec![]
}

#[query]
fn get_ipfs_stats() -> HashMap<String, u32> {
    let mut stats = HashMap::new();
    stats.insert("total_uploads".to_string(), 0);
    stats.insert("pinned_files".to_string(), 0);
    stats.insert("total_size_bytes".to_string(), 0);
    stats.insert("large_files".to_string(), 0);
    stats.insert("mvp_mode".to_string(), 1); // Indicate MVP mode is active
    stats
}

#[query]
fn transform(raw: TransformArgs) -> HttpResponse {
    let headers = vec![
        HttpHeader {
            name: "Content-Security-Policy".to_string(),
            value: "default-src 'self'".to_string(),
        },
        HttpHeader {
            name: "X-Content-Type-Options".to_string(),
            value: "nosniff".to_string(),
        },
    ];

    HttpResponse {
        status: raw.response.status.clone(),
        body: raw.response.body.clone(),
        headers,
    }
}

fn generate_upload_id() -> String {
    format!("ipfs_{}_{}", time(), ic_cdk::api::id())
}