use std::sync::Arc;
use crate::commands;
use crate::config::Config;
use anyhow::Result;
use log::{debug, error};
use poise::{serenity_prelude as serenity, Framework, FrameworkOptions};
use secrecy::ExposeSecret;
use serenity::{Client, GatewayIntents};
use serenity::all::UserId;

pub struct BotState {
    pub mason_user_id: Arc<UserId>,
}

pub type BotError = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, BotState, BotError>;

pub async fn client(config: &Config) -> Result<Client> {
    let intents = GatewayIntents::non_privileged()
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::GUILD_VOICE_STATES;

    let client = serenity::ClientBuilder::new(config.bot.token.expose_secret(), intents)
        .framework(build_framework(&config).await?)
        .await?;
    Ok(client)
}

async fn build_framework(config: &Config) -> Result<Framework<BotState, BotError>> {
    let mason_user_id = Arc::new(config.mason.user_id.clone());

    Ok(Framework::builder()
        .options(framework_options(config))
        .setup(|ctx, _, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(BotState {
                    mason_user_id,
                })
            })
        })
        .build())
}

fn framework_options(config: &Config) -> FrameworkOptions<BotState, BotError> {
    FrameworkOptions {
        commands: commands::commands(config),
        on_error: |error| Box::pin(on_error(error)),
        initialize_owners: true,
        reply_callback: Some(log_replies),
        ..Default::default()
    }
}

fn log_replies(_: Context, reply: poise::CreateReply) -> poise::CreateReply {
    debug!("Replied with embeds {:?}", reply.embeds);
    reply
}

async fn on_error(error: poise::FrameworkError<'_, BotState, BotError>) {
    match error {
        poise::FrameworkError::Setup { error, .. } => panic!("Failed to start bot: {:?}", error),
        poise::FrameworkError::Command { error, ctx, .. } => {
            error!("Error in command `{}`: {:?}", ctx.command().name, error,);
        }
        error => {
            if let Err(e) = poise::builtins::on_error(error).await {
                error!("Error while handling error: {}", e)
            }
        }
    }
}
