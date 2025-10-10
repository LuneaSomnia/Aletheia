# Aletheia - Truth Through Verification

Aletheia is a decentralized fact-checking platform built on the Internet Computer Protocol (ICP) that connects users seeking fact verification with expert Aletheians (fact-checkers). The platform combines blockchain technology, AI assistance, and gamified learning to create a transparent, reliable system for combating misinformation.

## 🌟 Features

### For Users
- **Claim Submission**: Submit text-based claims with context and sources for verification *(MVP: Media upload features coming soon)*
- **Real-time Tracking**: Monitor the progress of your claims through the verification process
- **Transparent Results**: Access detailed verdicts with evidence and reasoning
- **Escalation System**: Challenge verdicts through a structured escalation process
- **Learning Hub**: Improve fact-checking skills through gamified scenarios

### For Aletheians (Fact-checkers)
- **Professional Dashboard**: Manage assigned claims and track performance metrics
- **Evidence Analysis Tools**: AI-powered tools for research and verification *(MVP: Text-based analysis only)*
- **Reputation System**: Build credibility through accurate fact-checking
- **Financial Rewards**: Earn payments for quality verification work
- **Specialization Areas**: Focus on specific domains of expertise

### Platform Features
- **Blockchain Security**: Immutable storage of claims and verdicts on ICP
- **AI Integration**: Advanced AI tools for evidence analysis and claim processing
- **Liquid Glass UI**: Modern, responsive interface with particle effects
- **Multi-role Support**: Seamless experience for users, Aletheians, and administrators

## 🏗️ Architecture

### 3-Tier Assignment System

Aletheia implements a sophisticated 3-tier assignment system for claim verification:

#### Tier 1: Initial Verification
- **Eligibility**: Apprentice+ Aletheians with matching specializations
- **Assignment**: Automatic load-balanced assignment
- **Timeline**: 72-hour deadline
- **Purpose**: Primary fact-checking and verdict submission

#### Tier 2: Mini-Escalation (Peer Review)
- **Eligibility**: Journeyman+ Aletheians
- **Trigger**: Low confidence verdicts (<70%) or random sampling (10%)
- **Timeline**: 48-hour deadline
- **Purpose**: Quality assurance and peer validation

#### Tier 3: Escalation Review
- **Eligibility**: Expert+ Aletheians and Senior Admins
- **Trigger**: User escalations or disputed verdicts
- **Timeline**: 48-hour deadline
- **Purpose**: Final arbitration and dispute resolution

### Backend (Rust Canisters)
- **Auth Canister**: User authentication and session management
  - Enhanced password security with salting and strength validation
  - Session expiry management and cleanup
  - Password reset functionality
- **User Canister**: User profile and progress management
- **Aletheian Canister**: Fact-checker profiles and reputation system
- **Claim Canister**: Claim submission and verdict management
  - 3-tier assignment logic with automatic load balancing
  - Version tracking and claim history
  - Robust validation and error handling
- **Fact Ledger**: Immutable storage of verified facts
  - Enhanced search capabilities with keyword indexing
  - Append-only immutability guarantees
  - Advanced similarity matching
- **Escalation Canister**: Dispute resolution system
  - Automated escalation workflow management
  - Response tracking and metrics
- **Gamified Learning**: Educational scenarios and progress tracking
- **AI Service**: Integration with external AI APIs
- **Finance Canister**: Payment processing and commission management
- **Admin Canister**: Platform administration and moderation
  - Expanded governance and escalation management
  - Granular permission system
  - Bulk moderation capabilities
  - Platform health monitoring

### Frontend (Next.js)
- **React 18** with TypeScript
- **Next.js App Router** for modern routing
- **Tailwind CSS** for styling
- **Framer Motion** for animations
- **Role-based UI** with distinct experiences for users and Aletheians

## 🚀 Getting Started

### Prerequisites
- Node.js 18+
- Rust and Cargo
- DFX (DFINITY SDK)
- Internet Computer local replica

### Installation

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd aletheia
   ```

2. **Install dependencies**
   ```bash
   npm install
   cd frontend && npm install
   ```

3. **Start the local IC replica**
   ```bash
   dfx start --background
   ```

4. **Deploy canisters**
   ```bash
   dfx deploy --network local
   ```

5. **Start the frontend**
   ```bash
   npm run dev
   ```

6. **Access the application**
   - Frontend: http://localhost:3000
   - IC Dashboard: http://localhost:4943

## 🔧 Configuration

### Environment Variables

Create `.env` files for sensitive configuration:

```bash
# Backend (.env)
STRIPE_SECRET_KEY=sk_test_...
AI_API_KEY=your_openai_api_key
AI_API_URL=https://api.openai.com/v1

# Frontend (.env.local)
NEXT_PUBLIC_DFX_NETWORK=local
NEXT_PUBLIC_IC_HOST=http://localhost:4943
NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY=pk_test_...
```

## 📊 Business Model

- **Commission Structure**: 10% platform fee on Aletheian payments
- **Subscription Tiers**: Premium features for power users
- **Enterprise Solutions**: Custom fact-checking services for organizations

## 🛡️ Security

- **Blockchain Immutability**: All verdicts stored permanently on ICP
- **Role-based Access**: Strict permissions for different user types
- **Secure Payments**: Stripe integration with proper key management
- **Data Privacy**: GDPR-compliant data handling

## 🧪 Testing

```bash
# Run backend tests
cargo test

# Run frontend tests
cd frontend && npm test

# Run integration tests
npm run test:integration
```

## 📈 Roadmap

- [ ] Mobile application
- [ ] Advanced AI fact-checking models
- [ ] Multi-language support
- [ ] API for third-party integrations
- [ ] Advanced analytics dashboard

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🆘 Support

- Documentation: [docs.aletheia.com](https://docs.aletheia.com)
- Community: [Discord](https://discord.gg/aletheia)
- Issues: [GitHub Issues](https://github.com/aletheia/issues)

---

Built with ❤️ for truth and transparency