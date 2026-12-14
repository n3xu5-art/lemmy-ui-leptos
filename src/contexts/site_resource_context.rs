use crate::serverfns::get_site::{get_site, SiteResponse};
use leptos::prelude::{provide_context, Resource, ServerFnError};

pub type SiteResource = Resource<Result<SiteResponse, ServerFnError>>;

pub fn provide_site_resource_context() {
  let site_resource = Resource::new_blocking(|| (), |_| get_site());

  provide_context(site_resource);
}
