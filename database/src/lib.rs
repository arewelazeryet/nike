use std::env;

use color_eyre::eyre::{Result, eyre};
use mnemosyne::{
    database::scores::{DatabaseScore, LatestScore},
    state::State,
};
use rosu_v2::model::score::Score;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio_tungstenite::tungstenite::Message;

pub async fn initialize_database() -> Result<State> {
    let database_url = env::var("DATABASE_URL")?;
    let cache_url = env::var("CACHE_URL")?;

    State::new(&database_url, &cache_url)
        .await
        .map_err(|e| eyre!("Failed to initialize state: {e}"))
}

pub async fn database_loop(state: State, mut channel: UnboundedReceiver<Message>) {
    let mut scores_list: Vec<DatabaseScore> = Vec::with_capacity(2000);

    while let Some(res) = channel.recv().await {
        match res {
            Message::Binary(data) => {
                let score: Score = serde_json::from_slice(&data).unwrap();

                scores_list.push(Into::<DatabaseScore>::into(score));
            }
            Message::Text(text) => match text.as_str() {
                "start-batch" => {
                    scores_list.clear();
                    tracing::info!("batch start");
                    continue;
                }
                "end-batch" => {
                    tracing::info!("batch end, sizeof: {}", scores_list.len());

                    if let Err(error) = state.database().insert_score(scores_list.iter()).await {
                        tracing::error!(%error, "Failed to insert score batch");
                        continue;
                    }

                    if let Some(latest) = scores_list.iter().max_by_key(|score| score.id) {
                        let id = latest.id as i64;
                        let ended_at = latest.ended_at.to_owned();

                        if let Err(error) = state.set_scores_last_inserted(&Some(id)).await {
                            tracing::error!(%error, "Failed to update last inserted score cache");
                        }

                        if let Err(error) = state
                            .set_scores_latest_inserted(&LatestScore { id, ended_at })
                            .await
                        {
                            tracing::error!(%error, "Failed to update latest score cache");
                        }
                    }

                    continue;
                }
                _ => todo!(),
            },
            _ => todo!(),
        }
    }
}
