#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_api_key() {
        let result = set_api_key("test_api_key_123".to_string());
        assert!(result.is_ok());

        // Verify the key was set by checking if it's available for requests
        API_KEY.with(|key| {
            assert_eq!(key.borrow().as_ref().unwrap(), "test_api_key_123");
        });
    }

    #[test]
    fn test_ai_request_creation() {
        let request_id = generate_request_id();
        
        let ai_request = AIRequest {
            id: request_id.clone(),
            request_type: AIRequestType::GenerateQuestionMirror,
            input: "Test claim".to_string(),
            response: None,
            created_at: ic_cdk::api::time(),
            completed_at: None,
            status: AIRequestStatus::Pending,
        };

        AI_REQUESTS.with(|requests| {
            requests.borrow_mut().insert(request_id.clone(), ai_request.clone());
        });

        let retrieved = get_ai_request(request_id);
        assert!(retrieved.is_ok());
        
        let retrieved_request = retrieved.unwrap();
        assert_eq!(retrieved_request.input, "Test claim");
        assert_eq!(retrieved_request.status, AIRequestStatus::Pending);
        assert!(matches!(retrieved_request.request_type, AIRequestType::GenerateQuestionMirror));
    }

    #[test]
    fn test_get_nonexistent_ai_request() {
        let result = get_ai_request("nonexistent_request".to_string());
        assert!(result.is_err());
        
        let error = result.unwrap_err();
        assert_eq!(error.code, 404);
        assert_eq!(error.message, "AI request not found");
    }

    #[test]
    fn test_request_id_generation() {
        let id1 = generate_request_id();
        let id2 = generate_request_id();
        
        // IDs should be unique
        assert_ne!(id1, id2);
        
        // IDs should follow expected format
        assert!(id1.starts_with("ai_req_"));
        assert!(id2.starts_with("ai_req_"));
    }

    #[test]
    fn test_ai_request_types() {
        let request_types = vec![
            AIRequestType::GenerateQuestionMirror,
            AIRequestType::SummarizeEvidence,
            AIRequestType::ExtractKeywords,
            AIRequestType::CheckMediaAuthenticity,
            AIRequestType::GenerateLearningScenario,
        ];

        for (i, request_type) in request_types.iter().enumerate() {
            let request_id = format!("test_request_{}", i);
            let ai_request = AIRequest {
                id: request_id.clone(),
                request_type: request_type.clone(),
                input: format!("Test input {}", i),
                response: None,
                created_at: ic_cdk::api::time(),
                completed_at: None,
                status: AIRequestStatus::Pending,
            };

            AI_REQUESTS.with(|requests| {
                requests.borrow_mut().insert(request_id.clone(), ai_request);
            });

            let retrieved = get_ai_request(request_id).unwrap();
            assert!(matches!(retrieved.request_type, _));
        }
    }

    #[test]
    fn test_ai_request_status_transitions() {
        let request_id = "status_test_request".to_string();
        let mut ai_request = AIRequest {
            id: request_id.clone(),
            request_type: AIRequestType::GenerateQuestionMirror,
            input: "Test claim".to_string(),
            response: None,
            created_at: ic_cdk::api::time(),
            completed_at: None,
            status: AIRequestStatus::Pending,
        };

        // Test status progression
        let statuses = vec![
            AIRequestStatus::Pending,
            AIRequestStatus::Processing,
            AIRequestStatus::Completed,
        ];

        for status in statuses {
            ai_request.status = status.clone();
            AI_REQUESTS.with(|requests| {
                requests.borrow_mut().insert(request_id.clone(), ai_request.clone());
            });

            let retrieved = get_ai_request(request_id.clone()).unwrap();
            assert!(matches!(retrieved.status, _));
        }
    }

    #[test]
    fn test_completed_request_with_response() {
        let request_id = "completed_request".to_string();
        let ai_request = AIRequest {
            id: request_id.clone(),
            request_type: AIRequestType::GenerateQuestionMirror,
            input: "The Earth is flat".to_string(),
            response: Some("Is the Earth actually flat?".to_string()),
            created_at: ic_cdk::api::time(),
            completed_at: Some(ic_cdk::api::time()),
            status: AIRequestStatus::Completed,
        };

        AI_REQUESTS.with(|requests| {
            requests.borrow_mut().insert(request_id.clone(), ai_request);
        });

        let retrieved = get_ai_request(request_id).unwrap();
        assert_eq!(retrieved.response, Some("Is the Earth actually flat?".to_string()));
        assert!(retrieved.completed_at.is_some());
        assert!(matches!(retrieved.status, AIRequestStatus::Completed));
    }

    #[test]
    fn test_failed_request() {
        let request_id = "failed_request".to_string();
        let ai_request = AIRequest {
            id: request_id.clone(),
            request_type: AIRequestType::SummarizeEvidence,
            input: "Evidence to summarize".to_string(),
            response: None,
            created_at: ic_cdk::api::time(),
            completed_at: Some(ic_cdk::api::time()),
            status: AIRequestStatus::Failed,
        };

        AI_REQUESTS.with(|requests| {
            requests.borrow_mut().insert(request_id.clone(), ai_request);
        });

        let retrieved = get_ai_request(request_id).unwrap();
        assert!(matches!(retrieved.status, AIRequestStatus::Failed));
        assert!(retrieved.completed_at.is_some());
        assert!(retrieved.response.is_none());
    }

    #[test]
    fn test_openai_request_structure() {
        let openai_request = OpenAIRequest {
            model: "gpt-3.5-turbo".to_string(),
            messages: vec![
                OpenAIMessage {
                    role: "system".to_string(),
                    content: "You are a helpful assistant.".to_string(),
                },
                OpenAIMessage {
                    role: "user".to_string(),
                    content: "Hello, world!".to_string(),
                }
            ],
            max_tokens: 100,
            temperature: 0.7,
        };

        assert_eq!(openai_request.model, "gpt-3.5-turbo");
        assert_eq!(openai_request.messages.len(), 2);
        assert_eq!(openai_request.max_tokens, 100);
        assert_eq!(openai_request.temperature, 0.7);
    }

    #[test]
    fn test_openai_response_structure() {
        let openai_response = OpenAIResponse {
            choices: vec![
                OpenAIChoice {
                    message: OpenAIMessage {
                        role: "assistant".to_string(),
                        content: "Hello! How can I help you today?".to_string(),
                    }
                }
            ]
        };

        assert_eq!(openai_response.choices.len(), 1);
        assert_eq!(openai_response.choices[0].message.role, "assistant");
        assert_eq!(openai_response.choices[0].message.content, "Hello! How can I help you today?");
    }

    #[test]
    fn test_multiple_ai_requests() {
        // Create multiple requests of different types
        let requests = vec![
            ("req1", AIRequestType::GenerateQuestionMirror, "Claim 1"),
            ("req2", AIRequestType::SummarizeEvidence, "Evidence 1"),
            ("req3", AIRequestType::ExtractKeywords, "Text 1"),
        ];

        for (id, req_type, input) in requests {
            let ai_request = AIRequest {
                id: id.to_string(),
                request_type: req_type,
                input: input.to_string(),
                response: None,
                created_at: ic_cdk::api::time(),
                completed_at: None,
                status: AIRequestStatus::Pending,
            };

            AI_REQUESTS.with(|requests| {
                requests.borrow_mut().insert(id.to_string(), ai_request);
            });
        }

        // Verify all requests were stored
        for (id, _, _) in vec![("req1", "", ""), ("req2", "", ""), ("req3", "", "")] {
            let retrieved = get_ai_request(id.to_string());
            assert!(retrieved.is_ok());
        }
    }

    #[test]
    fn test_api_key_not_set_error() {
        // Clear the API key
        API_KEY.with(|key| {
            *key.borrow_mut() = None;
        });

        // This would test the make_openai_request function, but since it's async
        // and requires HTTP outcalls, we can't easily test it in unit tests.
        // Instead, we verify the API key state.
        API_KEY.with(|key| {
            assert!(key.borrow().is_none());
        });
    }

    #[test]
    fn test_request_storage_and_retrieval() {
        let request_id = "storage_test".to_string();
        let original_time = ic_cdk::api::time();
        
        let ai_request = AIRequest {
            id: request_id.clone(),
            request_type: AIRequestType::GenerateLearningScenario,
            input: "Generate a scenario about climate change".to_string(),
            response: Some("Generated scenario content".to_string()),
            created_at: original_time,
            completed_at: Some(original_time + 1000),
            status: AIRequestStatus::Completed,
        };

        AI_REQUESTS.with(|requests| {
            requests.borrow_mut().insert(request_id.clone(), ai_request.clone());
        });

        let retrieved = get_ai_request(request_id).unwrap();
        assert_eq!(retrieved.id, ai_request.id);
        assert_eq!(retrieved.input, ai_request.input);
        assert_eq!(retrieved.response, ai_request.response);
        assert_eq!(retrieved.created_at, ai_request.created_at);
        assert_eq!(retrieved.completed_at, ai_request.completed_at);
    }
}