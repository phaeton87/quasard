use super::*;
use std::collections::VecDeque;
struct Fake {
    replies: VecDeque<Value>,
    sent: Vec<(&'static str, Value)>,
}
impl Rpc for Fake {
    async fn call(&mut self, method: &'static str, params: Value) -> Result<Value> {
        self.sent.push((method, params));
        self.replies.pop_front().context("no reply")
    }
}
fn make(replies: Vec<Value>) -> Fake {
    Fake {
        replies: replies.into(),
        sent: vec![],
    }
}
fn rooms() -> HashMap<String, String> {
    HashMap::from([
        ("101".into(), "Кухня 2".into()),
        ("102".into(), "Кабинет".into()),
    ])
}
fn status(fan: i64, water: i64, map: i64) -> Value {
    json!([{"battery":91,"state":8,"fan_power":fan,"water_box_mode":water,"map_status":map*4}])
}
fn request(mode: Mode) -> Action {
    Action::Clean(Request {
        room: "кухня".into(),
        mode,
    })
}
#[tokio::test]
async fn read_and_recover() {
    let mut fake = make(vec![]);
    assert!(matches!(
        execute(&mut fake, &rooms(), Action::Status).await,
        Err(Failure::Offline)
    ));
    fake.replies = vec![status(102, 200, 5), json!([[24, "101"], [19, 102]])].into();
    let result = execute(&mut fake, &rooms(), Action::Status).await.unwrap();
    assert_eq!(result["rooms"]["кухня"], 24);
    assert_eq!(result["rooms"]["кабинет"], 19);
    assert_eq!(result["map"], 5);
    assert_eq!(result["state"], "charging");
    assert!(
        fake.sent
            .iter()
            .all(|(method, _)| method.starts_with("get_"))
    );
}
#[tokio::test]
async fn unknown_or_ambiguous_never_cleans() {
    for data in [json!([[23, 102]]), json!([[14, 101], [15, 101]]), json!([])] {
        let mut fake = make(vec![status(102, 200, 2), data]);
        assert!(
            execute(&mut fake, &rooms(), request(Mode::Vacuum))
                .await
                .is_err()
        );
        assert_eq!(fake.sent.len(), 2);
    }
}
#[tokio::test]
async fn fresh_segment_and_confirmed_mode() {
    let mut fake = make(vec![
        status(105, 235, 1),
        json!([24, 101]),
        json!(["ok"]),
        status(102, 200, 1),
        json!("ok"),
    ]);
    let result = execute(&mut fake, &rooms(), request(Mode::Vacuum))
        .await
        .unwrap();
    assert_eq!(result["segment_id"], 24);
    assert_eq!(
        fake.sent[4],
        ("app_segment_clean", json!([{"segments":[24]}]))
    );
    assert_eq!(fake.sent[2].1[0]["water_box_mode"], 200);
}
#[tokio::test]
async fn wet_mode() {
    let mut fake = make(vec![
        status(102, 200, 2),
        json!([19, 101]),
        json!([{"newFeatureInfoStr":"400000000000000000000000000"}]),
        json!("ok"),
        status(105, 235, 2),
        json!("ok"),
    ]);
    let result = execute(&mut fake, &rooms(), request(Mode::Mop))
        .await
        .unwrap();
    assert_eq!(result["mode"], "mop");
    assert_eq!(fake.sent[3].1[0]["water_box_mode"], 235);
    assert_eq!(fake.sent[3].1[0]["fan_power"], 105);
}
#[tokio::test]
async fn abort_if_mode_or_map_changes() {
    for after in [status(105, 235, 2), status(102, 200, 3)] {
        let mut fake = make(vec![
            status(105, 235, 2),
            json!([20, 101]),
            json!("ok"),
            after,
        ]);
        assert!(matches!(
            execute(&mut fake, &rooms(), request(Mode::Vacuum)).await,
            Err(Failure::Conflict(_))
        ));
        assert_eq!(fake.sent.len(), 4);
    }
}
#[tokio::test]
async fn resume_requires_pause() {
    let mut fake = make(vec![status(102, 200, 1)]);
    assert!(execute(&mut fake, &rooms(), Action::Resume).await.is_err());
    assert_eq!(fake.sent.len(), 1);
    fake.replies = vec![json!([{"state":10}]), json!("ok")].into();
    execute(&mut fake, &rooms(), Action::Resume).await.unwrap();
    assert_eq!(fake.sent[2].0, "app_start");
}
#[tokio::test]
async fn lost_ack_is_not_retried() {
    for (action, command) in [
        (Action::Dock, "app_charge"),
        (Action::Stop, "app_stop"),
        (Action::Pause, "app_pause"),
    ] {
        let mut fake = make(vec![]);
        assert!(matches!(
            execute(&mut fake, &rooms(), action).await,
            Err(Failure::Offline)
        ));
        assert_eq!(fake.sent, vec![(command, json!([]))]);
    }
}
