use crate::contexts::site_resource_context::SiteResource;
use leptos::prelude::*;

/// Shows its children only to a signed-in user, and `fallback` to everyone else.
///
/// It waits for the site resource, so the server renders the right one into the HTML; reading
/// "signed in?" outside a `Suspense` renders as signed out on the server, which without
/// JavaScript is final.
#[component]
pub fn SignedIn(children: ChildrenFn, #[prop(optional, into)] fallback: ViewFn) -> impl IntoView {
  let site_resource = expect_context::<SiteResource>();
  let children = StoredValue::new(children);

  view! {
    <Transition>
      {move || {
        let fallback = fallback.clone();
        Suspend::new(async move {
          let signed_in = site_resource.await.is_ok_and(|site| site.my_user.is_some());
          if signed_in { children.read_value()().into_any() } else { fallback.run().into_any() }
        })
      }}
    </Transition>
  }
}
