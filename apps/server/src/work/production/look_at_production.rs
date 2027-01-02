use futures_util::future::join_all;

use super::look_at_page::look_at_page;
use super::note_page_state::note_page_state;
use crate::work::flow::work_tools::WorkTools;

/// Looks once at every project's product.
pub async fn look_at_production(tools: &WorkTools, line_check_url: &str) {
    let known = tools.projects();
    let looks = known.configs.iter().filter_map(|(name, project)| {
        let production = project.production.as_ref()?;

        Some(async move {
            let state = look_at_page(&tools.http, &production.url, line_check_url).await;
            if let Err(error) = note_page_state(tools, name, production, state) {
                tracing::error!(project = %name, %error, "how a product is doing can't be kept");
            }
        })
    });
    join_all(looks).await;
}
