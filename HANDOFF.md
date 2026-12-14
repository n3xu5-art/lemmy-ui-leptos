# HANDOFF: lemmy-ui-leptos fork — wip/lemmy-ui-leptos-1.0-api

## What this is
This branch (`lemmy-1.0-api` locally) was never pushed to the fork's origin at all —
this wip branch is the first copy of it on GitHub. It pins to lemmy-client/
lemmy_db_schema_file 1.0.0-beta.2 (pinned exactly: lemmy_api_common doesn't re-export
ListingType/PostSortType, so this fork has to stay in step with lemmy-client's version
rather than floating). It adds:
- Server-side OAuth/OIDC login with PKCE (new base64/getrandom/serde_json/sha2 deps,
  feature-gated behind `ssr`), captcha on signup, registration flow
- Signup pages/forms, moderation pages (applications, modlog, reports)
- Create-post and create-comment flows, a reply form, a "signed in" component
- Supporting serverfn and UI wiring across posts/comments/communities

## Where it stands
Everything here is new work laid on top of existing serverfns/components, not yet
tested against a live Lemmy 1.0.0-beta.2 instance from this machine. No secrets or
client credentials are hardcoded — OAuth config is expected to come from the Lemmy
instance's site config, not from this code.

## Next steps
- Run against a real lemmy-server on 1.0.0-beta.2 to confirm the OAuth/PKCE flow and
  captcha actually round-trip.
- This is contribution work on top of LemmyNet/lemmy-ui-leptos — per the house rule,
  nothing from this gets posted/proposed upstream until Nova approves it.

## Only this machine can do
Nothing noted for this branch.
