2026-11-04

# Platform links research (Clerk, Next.js, schema.org)

Budget used: 9 page fetches (cap reached), 4 web searches. Items marked "opened: no" were located via search results only.

1. Clerk: Sign in with Apple
- URL: https://clerk.com/docs/authentication/social-connections/apple
- Title: "Add Apple as a social connection"
- Opened: yes
- Fact: Dev instances use Clerk's shared Apple credentials; production needs your own Services ID, private key, Team ID and Key ID, with the Clerk Frontend API domain and Return URL configured in Apple.

2. Clerk: email code (email OTP) sign-in strategy
- URL: https://clerk.com/docs/guides/development/custom-flows/authentication/email-sms-otp
- Title: "Build a custom sign-in flow with email or phone code"
- Opened: no (guessed URL /docs/authentication/email-otp returned 404; this URL came from search)
- Fact: Custom flow uses the `email_code` first-factor strategy; enable email code and disable password in the dashboard. Resend cooldown 30s, code valid 10 min (per search snippet).

3. Clerk: invitations (create invitation with redirect_url and public_metadata)
- URL: https://clerk.com/docs/reference/backend/invitations/create-invitation
- Title: "createInvitation() - Invitations"
- Opened: no (guessed Backend API tag URL returned 404; this came from search)
- Fact: Instance invitations accept redirectUrl and publicMetadata (snake_case in REST); rate limit 100 req/hour/instance. Whether Clerk sends the invitation email was NOT verified on an opened page; the "Invite users" guide (https://clerk.com/docs/guides/users/inviting) was listed in search but not opened.

4. Clerk: sign-up modes (public / restricted / waitlist)
- URL: https://clerk.com/docs/guides/secure/restricting-access
- Title: "Restricting access"
- Opened: yes
- Fact: Modes are Open (`public`), Invite-only (`restricted`), Waitlist (`waitlist`); restricted and waitlist let existing/invited users sign in and send invitation emails only when email is enabled. Per-area staff-only gating is not covered by these modes and needs app-level checks.

5. Next.js: sitemap.xml file convention
- URL: https://nextjs.org/docs/app/api-reference/file-conventions/metadata/sitemap
- Title: "sitemap.xml"
- Opened: yes
- Fact: `sitemap.(xml|js|ts)` in app/; for large sites use `generateSitemaps` (ids become /.../sitemap/[id].xml; 50,000 URLs per sitemap per Google's limit).

6. Next.js: opengraph-image / ImageResponse
- URL: https://nextjs.org/docs/app/api-reference/file-conventions/metadata/opengraph-image
- Title: "opengraph-image and twitter-image"
- Opened: yes
- Fact: Place opengraph-image.(jpg|png|gif) or a .tsx default export returning ImageResponse (from next/og) per route segment; export alt, size, contentType; 8MB OG limit.

7. Next.js: generateMetadata alternates (canonical, languages/hreflang)
- URL: https://nextjs.org/docs/app/api-reference/functions/generate-metadata
- Title: "generateMetadata"
- Opened: yes
- Fact: `alternates: { canonical, languages: { 'en-US': ..., 'de-DE': ... } }` emits canonical and hreflang alternate links; relative URLs need metadataBase.

8a. schema.org: Person
- URL: https://schema.org/Person
- Title: "Person - Schema.org Type"
- Opened: yes
- Fact: A person (alive, dead, undead, or fictional); subtype of Thing.

8b. schema.org: SportsEvent
- URL: https://schema.org/SportsEvent
- Title: "SportsEvent - Schema.org Type"
- Opened: yes
- Fact: Sports event type under Thing > Event; properties include homeTeam, awayTeam, sport.

Not opened: items 2 and 3 (URLs from search results only; the guessed URLs 404'd).
