# Environment Configuration for Aletheia MVP

This document outlines all the environment variables and API keys required to run the Aletheia decentralized web application in production.

## Required API Keys

### AI Service API Keys

The AI service canister requires the following API keys to be configured:

#### OpenAI API Key
- **Environment Variable**: `OPENAI_API_KEY`
- **Purpose**: Used for question generation, learning scenarios, and user response grading
- **Required for**: Question Mirror generation, Gamified Learning scenarios, AI-powered analysis
- **How to obtain**: Sign up at https://platform.openai.com/api-keys
- **Usage**: GPT-3.5-turbo for text generation and analysis

#### Claude API Key (Optional)
- **Environment Variable**: `CLAUDE_API_KEY`
- **Purpose**: Alternative AI service for enhanced analysis capabilities
- **Required for**: Advanced fact-checking analysis (optional fallback)
- **How to obtain**: Sign up at https://console.anthropic.com/
- **Usage**: Claude-3 for advanced reasoning and analysis

#### Google Search API
- **Environment Variable**: `GOOGLE_SEARCH_API_KEY`
- **Purpose**: Internet search functionality for fact-checking
- **Required for**: Searching the web for evidence and verification
- **How to obtain**: 
  1. Go to https://console.cloud.google.com/
  2. Enable the Custom Search JSON API
  3. Create credentials for the API
- **Usage**: Google Custom Search API for web search results

#### Google Search Engine ID
- **Environment Variable**: `GOOGLE_SEARCH_ENGINE_ID`
- **Purpose**: Specifies which search engine to use with Google Search API
- **Required for**: Google Search API functionality
- **How to obtain**: 
  1. Go to https://cse.google.com/
  2. Create a custom search engine
  3. Get the Search Engine ID from the setup page
- **Usage**: Identifies the specific search engine configuration

### Stripe Payment API Keys

The finance canister requires Stripe API keys for payment processing:

#### Stripe Secret Key
- **Environment Variable**: `STRIPE_SECRET_KEY`
- **Purpose**: Server-side payment processing
- **Required for**: Creating payment intents, processing payments
- **How to obtain**: 
  1. Sign up at https://dashboard.stripe.com/
  2. Go to Developers > API Keys
  3. Copy the Secret key (starts with sk_)
- **Usage**: Backend payment processing and webhook verification

#### Stripe Publishable Key
- **Environment Variable**: `STRIPE_PUBLISHABLE_KEY`
- **Purpose**: Client-side payment form integration
- **Required for**: Frontend payment forms
- **How to obtain**: 
  1. From Stripe Dashboard > API Keys
  2. Copy the Publishable key (starts with pk_)
- **Usage**: Frontend payment form initialization

#### Stripe Webhook Secret
- **Environment Variable**: `STRIPE_WEBHOOK_SECRET`
- **Purpose**: Webhook signature verification
- **Required for**: Secure webhook processing
- **How to obtain**: 
  1. In Stripe Dashboard, go to Developers > Webhooks
  2. Create a webhook endpoint
  3. Copy the Signing secret (starts with whsec_)
- **Usage**: Verifying webhook authenticity

## Configuration Instructions

### For Local Development

1. Create a `.env` file in the project root:
```bash
# AI Service API Keys
OPENAI_API_KEY=your_openai_api_key_here
CLAUDE_API_KEY=your_claude_api_key_here
GOOGLE_SEARCH_API_KEY=your_google_search_api_key_here
GOOGLE_SEARCH_ENGINE_ID=your_google_search_engine_id_here

# Stripe API Keys
STRIPE_SECRET_KEY=your_stripe_secret_key_here
STRIPE_PUBLISHABLE_KEY=your_stripe_publishable_key_here
STRIPE_WEBHOOK_SECRET=your_stripe_webhook_secret_here
```

2. Update the canister initialization code to read from environment variables:
   - In `canisters/ai_service/src/lib.rs`, replace placeholder values with actual environment variable reading
   - In `canisters/finance/src/lib.rs`, replace placeholder values with actual environment variable reading

### For Production Deployment

1. Set environment variables in your deployment environment:
```bash
# AI Service
export OPENAI_API_KEY="sk-your-actual-key"
export CLAUDE_API_KEY="sk-ant-your-actual-key"
export GOOGLE_SEARCH_API_KEY="your-google-api-key"
export GOOGLE_SEARCH_ENGINE_ID="your-search-engine-id"

# Stripe
export STRIPE_SECRET_KEY="sk_live_your-actual-key"
export STRIPE_PUBLISHABLE_KEY="pk_live_your-actual-key"
export STRIPE_WEBHOOK_SECRET="whsec_your-webhook-secret"
```

2. Update canister initialization to read from system environment variables

## Security Considerations

### API Key Security
- **Never commit API keys to version control**
- **Use environment variables for all sensitive data**
- **Rotate API keys regularly**
- **Use different keys for development and production**

### Stripe Security
- **Use test keys for development**
- **Use live keys only in production**
- **Verify webhook signatures**
- **Implement proper error handling**

### AI Service Security
- **Monitor API usage and costs**
- **Implement rate limiting**
- **Validate all inputs before sending to AI services**
- **Use appropriate model versions for cost optimization**

## Testing Configuration

### Test API Keys
For testing, you can use:
- **OpenAI**: Use test API key from OpenAI platform
- **Stripe**: Use test keys (start with sk_test_ and pk_test_)
- **Google**: Use test API key with limited quota

### Validation
Test each service individually:
1. **AI Service**: Test question generation and learning scenarios
2. **Stripe**: Test payment intent creation and webhook processing
3. **Search**: Test internet search functionality
4. **Fact Ledger**: Test search and retrieval functions

## Troubleshooting

### Common Issues
1. **API Key Not Found**: Ensure environment variables are properly set
2. **Invalid API Key**: Verify the key format and permissions
3. **Rate Limiting**: Implement exponential backoff and retry logic
4. **Webhook Failures**: Check webhook endpoint configuration

### Monitoring
- Monitor API usage and costs
- Set up alerts for failed API calls
- Track webhook delivery success rates
- Monitor canister performance and memory usage

## Cost Management

### OpenAI Usage
- Monitor token usage in OpenAI dashboard
- Implement caching for repeated requests
- Use appropriate models for different tasks

### Stripe Fees
- Monitor transaction fees
- Implement proper error handling to avoid failed charges
- Set up payment analytics

### Google Search API
- Monitor search quota usage
- Implement result caching
- Use appropriate search parameters to minimize API calls

## Support

For issues with:
- **OpenAI**: Contact OpenAI support
- **Stripe**: Contact Stripe support
- **Google**: Contact Google Cloud support
- **Aletheia**: Check the project documentation and GitHub issues
