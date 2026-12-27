//! Start the local contender only if the upstream is still silent. No
//! chunks from another provider can follow the first visible token.
use super::*;
use tokio::{sync::mpsc, task::JoinSet};
enum Event {
    Delta(String, String),
    Finished(Result<(String, String)>),
}
pub(super) async fn answer(
    app: &App,
    messages: Vec<Value>,
    wait: Duration,
    mut emit: impl FnMut(&str, &str) -> Result<()>,
) -> Result<(String, String)> {
    let mut tasks = JoinSet::new();
    let (tx, mut rx) = mpsc::unbounded_channel();
    let start = CancellationToken::new();
    let mut handles = vec![];
    for secondary in [false, true] {
        let (app, mut history, tx, trigger) =
            (app.clone(), messages.clone(), tx.clone(), start.clone());
        handles.push(tasks.spawn(async move {
            if secondary {
                tokio::select! {
                    _=tokio::time::sleep(wait)=>{},
                    _=trigger.cancelled()=>{},
                }
                history[0]["content"] = json!(warm::system(&app, true).await);
                if let Some(last) = history.last_mut() {
                    let time = chrono::Utc::now().with_timezone(&jobs::zone(&app));
                    last["content"] = json!(format!(
                        "[{}] {}",
                        time.format("%H:%M"),
                        s(&last["content"])
                    ));
                }
            }
            let request = Completion {
                app: &app,
                messages: &history,
                effort: "none",
                warmup: None,
                secondary,
            };
            let result = request
                .stream(|text, model| {
                    tx.send((secondary, Event::Delta(text.to_owned(), model.to_owned())))
                        .map_err(|_| anyhow::anyhow!("turn cancelled"))
                })
                .await;
            let _ = tx.send((secondary, Event::Finished(result)));
        }));
    }
    drop(tx);
    let mut winner = None;
    let mut finished = 0;
    while let Some((source, event)) = rx.recv().await {
        if winner.is_some_and(|id| id != source) {
            continue;
        }
        match event {
            Event::Delta(text, model) => {
                if winner.is_none() {
                    if text.trim().is_empty() {
                        continue;
                    }
                    winner = Some(source);
                    handles[usize::from(!source)].abort();
                }
                emit(&text, &model)?;
            }
            Event::Finished(result) => {
                finished += 1;
                if winner.is_some() || result.is_ok() || finished == 2 {
                    return result;
                }
                start.cancel();
            }
        }
    }
    anyhow::bail!("no model response")
}
