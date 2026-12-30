use agent_office::settings::discord_settings::DiscordSettings;
use agent_office::work::discord::coordinator_bot::CoordinatorBot;
use tokio::task::JoinHandle;

use super::fake_discord::{BOT_TOKEN, FakeDiscord, OWNER};
use super::fake_server::SERVER;
use super::work_office::WorkOffice;

/// Has the office's bot run against the stand-in for Discord.
pub fn connect_bot(office: &WorkOffice, discord: &FakeDiscord) -> JoinHandle<()> {
    let settings = DiscordSettings {
        owner_id: OWNER.to_owned(),
        server_id: SERVER.to_owned(),
        coordinator_token: BOT_TOKEN.to_owned(),
    };
    let bot = CoordinatorBot::new(reqwest::Client::new(), &discord.address, settings);
    let work = office.state.work.clone();
    work.tools.chat.join_discord(SERVER);

    tokio::spawn(async move { bot.run(&work).await })
}
