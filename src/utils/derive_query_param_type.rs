use crate::contexts::site_resource_context::SiteResource;
use lemmy_client::lemmy_api_common::{person::LocalUser, site::LocalSite};
use lemmy_db_schema_file::enums::{CommentSortType, ListingType, PostSortType};
use leptos::prelude::{Read, Signal};
use leptos_router::hooks::query_signal;

/// Converts a Lemmy enum to and from a URL query value.
///
/// Lemmy 1.0's enums no longer implement `FromStr` and `Display`. Links use Lemmy's API names
/// (`most_comments`); the older form (`MostComments`) is still read, so existing links keep
/// working.
pub trait QueryParam: Sized {
  fn from_param(value: &str) -> Option<Self>;
  fn to_param(&self) -> &'static str;
}

/// Lowercase and without underscores, so `MostComments` and `most_comments` compare equal.
fn normalize(value: &str) -> String {
  value
    .chars()
    .filter(|c| *c != '_')
    .map(|c| c.to_ascii_lowercase())
    .collect()
}

macro_rules! query_param {
  ($type:ty { $($variant:ident => $name:literal),+ $(,)? }) => {
    impl QueryParam for $type {
      fn from_param(value: &str) -> Option<Self> {
        let value = normalize(value);
        [$(<$type>::$variant),+]
          .into_iter()
          .find(|variant| normalize(variant.to_param()) == value)
      }

      // No wildcard arm: a variant added in a later Lemmy version fails to compile here.
      fn to_param(&self) -> &'static str {
        match self {
          $(<$type>::$variant => $name),+
        }
      }
    }
  };
}

query_param!(ListingType {
  All => "all",
  Local => "local",
  Subscribed => "subscribed",
  ModeratorView => "moderator_view",
  Suggested => "suggested",
});

query_param!(CommentSortType {
  Hot => "hot",
  Top => "top",
  New => "new",
  Old => "old",
  Controversial => "controversial",
});

query_param!(PostSortType {
  Active => "active",
  Hot => "hot",
  New => "new",
  Old => "old",
  Top => "top",
  MostComments => "most_comments",
  NewComments => "new_comments",
  Controversial => "controversial",
  Scaled => "scaled",
});

fn derive_link_type<T>(
  site_resource: SiteResource,
  key: &'static str,
  get_user_default: impl Fn(&LocalUser) -> T + Send + Sync + 'static,
  get_site_default: impl Fn(&LocalSite) -> T + Send + Sync + 'static,
) -> Signal<T>
where
  T: Copy + Default + Send + Sync + QueryParam + PartialEq + 'static,
{
  let (query_type, _) = query_signal::<String>(key);

  Signal::derive(move || {
    // The warning "you are reading a resource in `hydrate` mode outside a <Suspense/> or <Transition/> or effect."
    // is a false positive that occurs dues to a bug in Leptos.
    // See https://github.com/leptos-rs/leptos/issues/3372
    let site_response = site_resource.read();
    let site_response = site_response
      .as_ref()
      .and_then(|site_response| site_response.as_ref().ok());

    query_type
      .read()
      .as_deref()
      .and_then(T::from_param)
      .or_else(|| {
        site_response.and_then(|site_response| {
          site_response
            .my_user
            .as_ref()
            .map(|my_user| get_user_default(&my_user.local_user_view.local_user))
        })
      })
      .or_else(|| {
        site_response
          .map(|site_response| get_site_default(&site_response.site.site_view.local_site))
      })
      .unwrap_or_default()
  })
}

pub fn derive_sort_type(site_resource: SiteResource) -> Signal<PostSortType> {
  derive_link_type(
    site_resource,
    "sort",
    |u| u.default_post_sort_type,
    |s| s.default_post_sort_type,
  )
}

pub fn derive_listing_type(site_resource: SiteResource) -> Signal<ListingType> {
  derive_link_type(
    site_resource,
    "listingType",
    |u| u.default_listing_type,
    |s| s.default_post_listing_type,
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn query_params_round_trip() {
    for sort in [
      PostSortType::Active,
      PostSortType::MostComments,
      PostSortType::Scaled,
    ] {
      assert_eq!(PostSortType::from_param(sort.to_param()), Some(sort));
    }
    for listing in [ListingType::All, ListingType::ModeratorView] {
      assert_eq!(ListingType::from_param(listing.to_param()), Some(listing));
    }
  }

  #[test]
  fn query_params_read_old_links() {
    assert_eq!(
      PostSortType::from_param("MostComments"),
      Some(PostSortType::MostComments)
    );
    assert_eq!(
      ListingType::from_param("ModeratorView"),
      Some(ListingType::ModeratorView)
    );
    assert_eq!(PostSortType::from_param("bogus"), None);
  }
}
