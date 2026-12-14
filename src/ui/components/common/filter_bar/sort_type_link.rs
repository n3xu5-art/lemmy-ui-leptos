use crate::{
  contexts::site_resource_context::SiteResource,
  utils::{derive_sort_type, traits::BoolOptionStr, QueryParam},
};
use lemmy_db_schema_file::enums::PostSortType;
use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_query_map};

#[component]
pub fn SortTypeLink(link_sort_type: PostSortType, text: Signal<String>) -> impl IntoView {
  let query = use_query_map();
  let site_resource = expect_context::<SiteResource>();
  let sort_type = derive_sort_type(site_resource);

  view! {
    <li>
      <A
        href=move || {
          let mut query = query.get();
          query.replace("sort", link_sort_type.to_param().to_string());
          query.to_query_string()
        }

        attr:class="aria-selected:btn-active"
        attr:aria-selected=move || { (sort_type.get() == link_sort_type).then_str() }
      >
        {text}
      </A>
    </li>
  }
}
