// scripts/bootstrap_structure.js
// Bootstrap the refined project structure for Aletheia (production-ready, complete design)

const fs = require("fs");
const path = require("path");

console.log("🚀 Bootstrap script started for Aletheia refined version");

const structure = [
  // Root config & metadata
  "Aletheia/Cargo.toml",
  "Aletheia/dfx.json",
  "Aletheia/package.json",
  "Aletheia/tsconfig.json",
  "Aletheia/next.config.js",
  "Aletheia/tailwind.config.js",
  "Aletheia/postcss.config.js",
  "Aletheia/README.md",
  "Aletheia/LICENSE",
  "Aletheia/SECURITY.md",
  "Aletheia/CODE_OF_CONDUCT.md",
  "Aletheia/CONTRIBUTING.md",
  "Aletheia/.gitignore",
  "Aletheia/.env",
  "Aletheia/.env.example",

  // Shared crate (Rust) for types
  "Aletheia/shared/Cargo.toml",
  "Aletheia/shared/src/lib.rs",
  "Aletheia/shared/generated/README.md",
  "Aletheia/shared/generated/candid_bindings.d.ts",  // placeholder for generated TS binding

  // Backend canisters
  // Auth
  "Aletheia/canisters/auth/Cargo.toml",
  "Aletheia/canisters/auth/src/lib.rs",
  "Aletheia/canisters/auth/auth.did",
  "Aletheia/canisters/auth/tests.rs",
  "Aletheia/canisters/auth/README.md",

  // User
  "Aletheia/canisters/user/Cargo.toml",
  "Aletheia/canisters/user/src/lib.rs",
  "Aletheia/canisters/user/user.did",
  "Aletheia/canisters/user/tests.rs",
  "Aletheia/canisters/user/README.md",

  // Aletheian
  "Aletheia/canisters/aletheian/Cargo.toml",
  "Aletheia/canisters/aletheian/src/lib.rs",
  "Aletheia/canisters/aletheian/aletheian.did",
  "Aletheia/canisters/aletheian/tests.rs",
  "Aletheia/canisters/aletheian/README.md",

  // Claim
  "Aletheia/canisters/claim/Cargo.toml",
  "Aletheia/canisters/claim/src/lib.rs",
  "Aletheia/canisters/claim/claim.did",
  "Aletheia/canisters/claim/tests.rs",
  "Aletheia/canisters/claim/README.md",

  // Fact Ledger
  "Aletheia/canisters/fact_ledger/Cargo.toml",
  "Aletheia/canisters/fact_ledger/src/lib.rs",
  "Aletheia/canisters/fact_ledger/fact_ledger.did",
  "Aletheia/canisters/fact_ledger/tests.rs",
  "Aletheia/canisters/fact_ledger/README.md",

  // Escalation
  "Aletheia/canisters/escalation/Cargo.toml",
  "Aletheia/canisters/escalation/src/lib.rs",
  "Aletheia/canisters/escalation/escalation.did",
  "Aletheia/canisters/escalation/tests.rs",
  "Aletheia/canisters/escalation/README.md",

  // Gamified Learning
  "Aletheia/canisters/gamified_learning/Cargo.toml",
  "Aletheia/canisters/gamified_learning/src/lib.rs",
  "Aletheia/canisters/gamified_learning/gamified_learning.did",
  "Aletheia/canisters/gamified_learning/tests.rs",
  "Aletheia/canisters/gamified_learning/README.md",

  // AI Service
  "Aletheia/canisters/ai_service/Cargo.toml",
  "Aletheia/canisters/ai_service/src/lib.rs",
  "Aletheia/canisters/ai_service/ai_service.did",
  "Aletheia/canisters/ai_service/tests.rs",
  "Aletheia/canisters/ai_service/README.md",

  // Admin
  "Aletheia/canisters/admin/Cargo.toml",
  "Aletheia/canisters/admin/src/lib.rs",
  "Aletheia/canisters/admin/admin.did",
  "Aletheia/canisters/admin/tests.rs",
  "Aletheia/canisters/admin/README.md",

  // Finance
  "Aletheia/canisters/finance/Cargo.toml",
  "Aletheia/canisters/finance/src/lib.rs",
  "Aletheia/canisters/finance/finance.did",
  "Aletheia/canisters/finance/tests.rs",
  "Aletheia/canisters/finance/README.md",

  // Frontend (Next.js, single app, with both user & aletheian flows)
  "Aletheia/frontend/src/app/layout.tsx",
  "Aletheia/frontend/src/app/page.tsx",               // landing / homepage
  "Aletheia/frontend/src/app/(auth)/login/page.tsx",
  "Aletheia/frontend/src/app/(auth)/signup/user/page.tsx",
  "Aletheia/frontend/src/app/(auth)/signup/aletheian/page.tsx",
  "Aletheia/frontend/src/app/user/dashboard/page.tsx",
  "Aletheia/frontend/src/app/user/profile/page.tsx",
  "Aletheia/frontend/src/app/user/submit-claim/page.tsx",
  "Aletheia/frontend/src/app/user/ongoing-claims/page.tsx",
  "Aletheia/frontend/src/app/user/past-claims/page.tsx",
  "Aletheia/frontend/src/app/user/claim-details/[claimId]/page.tsx",
  "Aletheia/frontend/src/app/user/gamified-learning-gym/page.tsx",

  "Aletheia/frontend/src/app/aletheian/dashboard/page.tsx",
  "Aletheia/frontend/src/app/aletheian/assigned-claims/page.tsx",
  "Aletheia/frontend/src/app/aletheian/current-claim/page.tsx",
  "Aletheia/frontend/src/app/aletheian/escalation/page.tsx",
  "Aletheia/frontend/src app/aletheian/finance/page.tsx",
  "Aletheia/frontend/src/app/aletheian/profile/page.tsx",
  "Aletheia/frontend/src/app/aletheian/about/page.tsx",

  "Aletheia/frontend/src/app/shared/support/page.tsx",
  "Aletheia/frontend/src/app/user/settings/page.tsx",
  "Aletheia/frontend/src/app/aletheian/settings/page.tsx",
  
  "Aletheia/frontend/src/components/GlassCard.tsx",
  "Aletheia/frontend/src/components/GoldButton.tsx",
  "Aletheia/frontend/src/components/PurpleButton.tsx",
  "Aletheia/frontend/src/components/ClaimForm.tsx",
  "Aletheia/frontend/src/components/ClaimRecord.tsx",
  "Aletheia/frontend/src/components/ClaimStatus.tsx",
  "Aletheia/frontend/src/components/QuestionMirror.tsx",
  "Aletheia/frontend/src/components/FactCheckResult.tsx",
  "Aletheia/frontend/src/components/EvidenceReview.tsx",
  "Aletheia/frontend/src/components/EscalationReview.tsx",
  "Aletheia/frontend/src/components/ReputationBadge.tsx",
  "Aletheia/frontend/src/components/ProgressBar.tsx",
  "Aletheia/frontend/src/components/MilestonesList.tsx",
  "Aletheia/frontend/src/components/MiniTasksList.tsx",
  "Aletheia/frontend/src/components/NotificationBanner.tsx",
  "Aletheia/frontend/src/components/FlagVerdictForm.tsx",

  "Aletheia/frontend/src/services/auth.ts",
  "Aletheia/frontend/src/services/claim.ts",
  "Aletheia/frontend/src/services/user.ts",
  "Aletheia/frontend/src/services/aletheian.ts",
  "Aletheia/frontend/src/services/finance.ts",
  "Aletheia/frontend/src/services/escalation.ts",
  "Aletheia/frontend/src/services/ai.ts",
  
  "Aletheia/frontend/src/state/store.ts",
  "Aletheia/frontend/src/state/hooks.ts",
  
  "Aletheia/frontend/src/utils/helpers.ts",
  "Aletheia/frontend/src/utils/formatters.ts",
  "Aletheia/frontend/src/utils/constants.ts",

  "Aletheia/frontend/public/favicon.ico",
  "Aletheia/frontend/public/textures/glass-effect.png",
  "Aletheia/frontend/public/textures/background-user.jpg",
  "Aletheia/frontend/public/textures/background-aletheian.jpg",
  "Aletheia/frontend/public/icons/torch.svg",
  "Aletheia/frontend/public/icons/scales.svg",
  "Aletheia/frontend/public/icons/magnifier.svg",
  "Aletheia/frontend/public/icons/computer.svg",

  // Tests
  "Aletheia/tests/backend/auth_integration.rs",
  "Aletheia/tests/backend/claim_flow.rs",
  "Aletheia/tests/e2e/user_flow.md",
  "Aletheia/tests/e2e/aletheian_flow.md"
];

structure.forEach(item => {
  const fullPath = path.resolve(item);
  const isFile = path.extname(fullPath) !== "";

  if (isFile) {
    fs.mkdirSync(path.dirname(fullPath), { recursive: true });
    fs.writeFileSync(fullPath, "");
    console.log("📄 Created file:", fullPath);
  } else {
    fs.mkdirSync(fullPath, { recursive: true });
    console.log("📁 Created folder:", fullPath);
  }
});

console.log("✅ Aletheia refined structure created successfully.");
