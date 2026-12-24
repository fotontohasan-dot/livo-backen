# বাধ্যতামূলক ২৫টি পরীক্ষা

সব একসাথে: `npm run test:security-25` (লোকাল PostgreSQL লাগে, `docs/TESTING.md`)। প্রতিটা PR-এর CI-তেও চলে। মোবাইলের পথ: `npx playwright test tests/e2e/playerPath.spec.js`।

| # | পরীক্ষা | ফাইল |
|---|---|---|
| 1 | পাসওয়ার্ড ও গোপন মান | `security/userJsonLeakSweep`, `security/staffJsonLeakSweep` (অ্যাডমিন ও এজেন্ট), `security/responseShape` (Socket-সহ) |
| 2 | এক ইউজার থেকে আরেকজন | `security/twoUserOwnership`, `security/ownerScopedQueries` |
| 3 | ডিপোজিট ও উইথড্রর গোপনীয়তা | `security/moneyPrivacy` |
| 4 | KYC-এর গোপনীয়তা | `security/kyc`, `integration/kycEncryption`, `security/moneyPrivacy` |
| 5 | API-র অনুমতি | `security/endpointAuthSweep`, `security/routeAccessMatrix` |
| 6 | IDOR/BOLA | `security/routeOwnershipSweep`, `security/deviceSessionIdor` |
| 7 | SQL injection | `security/rawOutputBaseline`, `security/inputBoundary`, `security/inputAttacks` |
| 8 | XSS | `security/storedXssSweep`, `security/adminReflectedOutput` |
| 9 | CSRF | `security/csrf` |
| 10 | Session fixation | `security/authSecurity`, `security/accountLifecycleSecurity`, `security/criticalAdminStepUp` |
| 11 | Token replay | `security/twoFactorSingleUse`, `persistentSession.integration` (refresh token) |
| 12 | Brute force | `security/loginLockoutAbuse`, `security/rateLimitAuditMatrix` |
| 13 | অ্যাডমিনের ক্ষমতা | `security/privilegeEscalationGuard`, `security/rbac` |
| 14 | Callback replay | `security/walletCallback`, `integration/providerWalletIdempotency` |
| 15 | একই ডিপোজিট দুবার | `integration/depositTransactionIdUniqueness` |
| 16 | একসাথে অনেক উইথড্র | `integration/moneyConcurrency20`, `integration/withdrawalDuplicateApproval`, `integration/tamperedMoneyRequests` |
| 17 | একই টাকা দুবার খরচ | `integration/concurrentDebitRace` |
| 18 | Socket-এ অননুমোদিত ঢোকা | `security/socketAuthorization`, `security/socketHandshakeLive` |
| 19 | ডাটাবেসের অনুমতি | `integration/appDatabaseRole`, `integration/dbAccessWatch` |
| 20 | সারি আলাদা রাখা | `integration/rowSecurity` |
| 21 | Source map | `security/codeExposureHardening` |
| 22 | কাঁচা JavaScript | `security/clientJsGate` |
| 23 | প্রোভাইডারের স্বাক্ষর | `security/providerSignatureSweep`, `security/walletCallbackConfig` |
| 24 | ব্যাকআপ ফেরানো | `integration/backupRestoreDrill` (staging-এ আসলটা হাতে: `docs/STAGING_SETUP.md`) |
| 25 | সাধারণ ইউজারের পুরো পথ | `integration/fullPlayerPath`, `integration/userJourney`, `e2e/playerPath` |
