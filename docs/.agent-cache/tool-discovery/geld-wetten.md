# Tool discovery: Stripe and Solana wallet adapter (2026-11-04)

Installed skills checked first (/Users/arminajdarpasic/.claude/skills/): no stripe, solana, or web3 skill present. Nothing skipped.

"verified" = `npx -y skills add <repo> --list` succeeded and the repo lists the skill. "find only" = appeared in `skills find` but not confirmed via --list. Installs are the skills.sh counts from `find`.

## Stripe skills
- stripe/ai@stripe-best-practices: verified (repo list), 31.8K installs. Official Stripe repo; general Stripe integration guidance, a good first install.
- stripe/ai@connect-recommend: verified (repo list), 3.7K installs. Connect account type and payout-flow choice.
- stripe/ai@connect-required-verification-information: verified (repo list), 1.4K installs. KYC/verification fields for connected accounts.
- stripe/ai@stripe-pay: find only, 643 installs. Checkout/payment-intent flows.
- stripe/ai@stripe-apps: verified (repo list), 1.6K installs. Only if building Stripe Dashboard extensions, which BoxingGPT does not need.
- hookdeck/webhook-skills@stripe-webhooks: find only (repo lists 810 skills; this one not individually confirmed), 598 installs. Webhook signature verification and event handling.
- docs.stripe.com@stripe-docs / docs.stripe.com@stripe-pay: find only, 21.1K / 5.8K installs. Official docs-site skills, not verified via --list.

Skip: stripe-connect skills from unknown owners (1 to 24 installs), agentskillexchange/* Stripe Connect skills (1 install).

## Stripe MCP
- Official: hosted server at https://mcp.stripe.com, docs at https://docs.stripe.com/mcp (public preview). Setup via `stripe agent setup` (Stripe CLI plugin) or a manual config entry pointing at the URL. Also a local npm package `@stripe/mcp` (restricted API key). Source: docs.stripe.com/mcp, github.com/stripe/ai.
- Not verified by install (web-search only). Note: API keys without the Agent tag stop working December 2026; migration due 2026-11-30.
- Sources: https://docs.stripe.com/mcp , https://github.com/stripe/ai/blob/main/tools/modelcontextprotocol/README.md

## Solana wallet adapter skills
- solana-foundation/solana-dev-skill@solana-dev: verified (repo list), 106.4K installs. Official Solana Foundation. Covers wallet connection (@solana/kit-plugin-wallet, @solana/react) and transaction building. Best fit for connect-wallet plus sign-prepared-transaction in React.
- solana-mobile/solana-mobile-skills@solana-mobile-wallet: find only, 13.3K installs. Mobile (MWA) focus, not browser React; low fit.
- anza-xyz (solana-wallet-adapter repo): NOT verified. `--list` failed with an authentication error on clone, and no anza-xyz skill appeared in find. Do not rely on it without checking the repo directly.
- sendaifun/skills@solana-kit: find only, 349 installs. Third-party; unverified.

## Web3 wallet (generic)
- trustwallet/tw-agent-skills@trust-web3-provider: find only, 10 installs. Low fit.
- 0motionguy/gicm@web3-wallet-integration: find only, 1 install. Skip.

## Solana / web3 MCP
- Not searched (the 2-search budget went to Stripe MCP). No candidate recorded.
