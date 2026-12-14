use lemmy_client::lemmy_api_common::{
  community::Community,
  person::Person,
  site::{LocalSite, Site},
};

#[derive(Clone)]
pub struct SiteSidebarData {
  pub site: Site,
  pub admins: Vec<Person>,
  /// Lemmy 1.0 keeps the instance's counts on `LocalSite`.
  pub local_site: LocalSite,
}

#[derive(Clone)]
pub struct CommunitySidebarData {
  pub community: Community,
  pub moderators: Vec<Person>,
}

#[derive(Clone)]
pub enum SidebarData {
  Site(SiteSidebarData),
  Community(CommunitySidebarData),
}
