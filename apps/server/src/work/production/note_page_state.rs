use super::outage::Outage;
use super::page_state::PageState;
use super::production_topic::production_topic;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;
use crate::workspace::production_config::ProductionConfig;

/// Keeps what a look at a project's product told. The owner hears once that it's down, at any hour,
/// and with the next news that it's back.
pub fn note_page_state(
    tools: &WorkTools,
    project: &str,
    config: &ProductionConfig,
    state: PageState,
) -> rusqlite::Result<()> {
    let store = &tools.store;
    let now = tools.clock.now();
    let topic = production_topic(project);
    let outage: Option<Outage> = store.value(&topic)?.flatten();
    match state {
        PageState::Unknown => Ok(()),
        PageState::Up => {
            let Some(outage) = outage else {
                return Ok(());
            };
            store.set_value(&topic, &None::<Outage>)?;
            if outage.is_told {
                let minutes = (now - outage.since) / 60;
                let text = format!("{project} is back up. It was down for about {minutes} minutes.");
                tools.tell_owner(OwnerNote::news(&topic, text).about(project));
            }

            Ok(())
        }
        PageState::Down(how) => {
            let mut outage = outage.unwrap_or(Outage {
                since: now,
                is_told: false,
            });
            if !outage.is_told && now - outage.since >= i64::from(config.down_after_minutes) * 60 {
                outage.is_told = true;
                tools.tell_owner(
                    OwnerNote::production_down(
                        &topic,
                        format!(
                            "🔴 {project} is down in production: {how}. Bringing it back is yours, I can't touch \
                         production. Want us to look for the cause? Say “{project}: find out why production is down”."
                        ),
                    )
                    .about(project),
                );
            }

            store.set_value(&topic, &Some(outage))
        }
    }
}
