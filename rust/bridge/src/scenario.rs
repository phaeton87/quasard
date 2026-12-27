const RULES: &[(&str, &str, &[&str])] = &[
    (
        "tv_off",
        "Выключить телевизор",
        &[
            r"(?:выключ|отключ|погас|убери)\w*\s+(?:наш\s+|наше\s+)?телевизор",
            r"телевизор\s+(?:выключ|отключ|погас)",
        ],
    ),
    (
        "tv_on",
        "Включить телевизор и Emby",
        &[
            r"(?:включ|запусти|подними)\w*\s+(?:наш\s+)?телевизор",
            r"телевизор\s+(?:включ|запусти)",
            r"(?:включ|запусти)\w*\s+emby",
        ],
    ),
    (
        "music_off",
        "Пауза музыки",
        &[
            r"(?:поставь|останов|приостанов|выключ)\w*\s+музык\w*",
            r"музык\w*\s+(?:на паузу|останов|приостанов|выключ)",
            r"(?:останов|приостанов)\w*\s+плейлист",
        ],
    ),
    (
        "music_on",
        "Включить музыку",
        &[
            r"(?:включи|запусти|вруби)\w*\s+(?:мою\s+|нам\s+)?(?:музыку|музычку|музыка|волну)",
            r"(?:музыку|музычку|музыка|волну)\s+(?:включи|запусти|вруби)",
            r"(?:поставь|вруби|начни|запусти|включи)\w*\s+(?:тих\w+|негромк\w+|спокойн\w+|фонов\w+|легк\w+|романтичн\w+)\s+музык\w*",
        ],
    ),
    (
        "vacuum_dock",
        "Пылесос на базу",
        &[
            r"(?:отправ|верни|постав|посад)\w*\s+(?:робот\s+|робота\s+)?пылесос\w*\s+(?:на базу|на зарядку|домой|заряжаться)",
            r"пылесос\w*\s+(?:на базу|домой)",
        ],
    ),
    (
        "vacuum_mop_all",
        "Помыть всю квартиру",
        &[
            r"(?:помой|помыть|вымой|помоем)\w*\s+всю\s+квартиру",
            r"всю\s+квартиру\s+(?:помой|помыть|мопом|влажной уборкой)",
        ],
    ),
    (
        "vacuum_all",
        "Убрать всю квартиру",
        &[
            r"(?:убери|пропылесось|очисти|пропылесось)\w*\s+всю\s+квартиру",
            r"всю\s+квартиру\s+(?:убери|пропылесось|очисти)",
        ],
    ),
    (
        "lotok_clean",
        "Очистить лоток",
        &[
            r"(?:очисти|убери|почисти|помой)\w*\s+лоток",
            r"лоток\s+(?:очисти|убери|почисти|помой)",
        ],
    ),
    (
        "lotok_flatten",
        "Разровнять наполнитель",
        &[r"разровня\w*\s+наполнитель", r"наполнитель\s+разровня\w*"],
    ),
];
const NEGATION_RE: &str = r"^(?:не|без|лучше не|не надо)\b|\bне\s+(?:нужно|надо|стоит|буду)\b";
const QUIET_RE: &str = r"\b(?:тих\w+|негромк\w+|спокойн\w+|фонов\w+|легк\w+|романтичн\w+)\b";
const ROOM_RE: &str = r"\b(?:коридор|кухн\w*|кабинет|прихож\w*|гостин\w*|спальн\w*|зал|ванн\w*)\b";
const AMBIGUOUS_RE: &str =
    r"\b(?:его|её|ей|их|там|тут|это|оно|ему|себе)\b|потише|погромче|громче|тише";
const SPLIT_RE: &str = r"[,;\n]+|\s+и\s+|\s+потом\s+|\s+затем\s+|\s+после\s+этого\s+";
const FILLER_RE: &str = r"^(?:пожалуйста|давай|давай же|нужно|чтобы|можно|эй)\s+";

use super::*;
use kolonka_station::commands::{ScenarioRules, interval};
use panel::{User, conflict, invalid};
use regex::Regex;
use rusqlite::{Connection, params};
use std::sync::LazyLock;
use workspace::short;
static CLASSIFY: LazyLock<ScenarioRules> = LazyLock::new(|| {
    ScenarioRules::new(
        RULES
            .iter()
            .map(|(_, _, row)| row.iter().map(|s| (*s).to_owned()).collect())
            .collect(),
        NEGATION_RE,
        QUIET_RE,
        ROOM_RE,
        AMBIGUOUS_RE,
    )
    .unwrap()
});
static SPLIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(SPLIT_RE).unwrap());
static FILLER: LazyLock<Regex> = LazyLock::new(|| Regex::new(FILLER_RE).unwrap());
pub fn parse(text: &str) -> Vec<Value> {
    let n = local::normal(text);
    SPLIT.split(&n).filter(|s|!s.trim().is_empty()).map(|part|{
        let clean=FILLER.replace(part,"");
        let clause=clean.trim_matches([' ','.',',',':',';','-','—']);
        let (secs,body)=interval(&local::digits(clause));
        let (status,index,quiet)=CLASSIFY.classify(&body);
        let action=index.map(|i|RULES[i].0);
        let note=match status{
            "negation"=>"Шаг с отрицанием не исполняется и не сохраняется.",
            "room"=>"Уборка отдельной комнаты в сценарии не поддерживается.",
            "ambiguous"=>"Назови устройство и действие точнее.",
            "ok" if action==Some("music_on")&&quiet=>"Громкость в сценариях не настраивается.",
            "ok"=>"",
            _=>"Шаг не распознан. Назови действие точнее."
        };
        json!({"text":clause,"action":action,"label":index.map_or("",|i|RULES[i].1),"delay_s":secs.unwrap_or_default() as u64,"note":note,"status":if status=="room"{"unknown"}else{status}})
    }).collect()
}
pub fn runs(db: &Connection, user: &User, label: &str, cancel: Option<i64>) -> Reply<Value> {
    let label = label.trim().to_lowercase();
    if label.is_empty() {
        return Err(invalid());
    }
    let mut runs = Vec::new();
    for mut r in db::rows(
        db,
        "SELECT id,label,due,status,payload FROM jobs WHERE device=? AND kind='action' AND due>? ORDER BY id DESC LIMIT 500",
        params![user.home, now() - 30. * 86400.],
    )? {
        let p: Value = serde_json::from_str(s(&r["payload"])).unwrap_or_default();
        if p["delayed"] != true || s(&p["scenario"]).to_lowercase() != label {
            continue;
        }
        if let Some(id) = cancel {
            if int(&r["id"]) != id {
                continue;
            }
            if db.execute(
                "UPDATE jobs SET status='cancelled' WHERE id=? AND status IN ('paused','active')",
                [id],
            )? != 1
            {
                return Err(conflict());
            }
            return Ok(json!({"ok":true}));
        }
        r.as_object_mut().unwrap().remove("payload");
        r["action"] = p["action"].clone();
        r["missed"] = json!(p["missed_downtime"] == true);
        runs.push(r);
    }
    if cancel.is_some() {
        return Err(reject(404, "Запуск не найден"));
    }
    Ok(json!({"runs":runs}))
}
async fn schedule(
    app: &App,
    id: String,
    action: String,
    name: String,
    delay: f64,
) -> Reply<String> {
    let tz = jobs::zone(app);
    let label = RULES
        .iter()
        .find(|a| a.0 == action)
        .ok_or_else(invalid)?
        .1
        .to_lowercase();
    if !(1.0..=365. * 86400.).contains(&delay) {
        return Err(invalid());
    }
    app.db.run(move|db|{
        let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let existing=db::rows(&tx,"SELECT due,payload FROM jobs WHERE device=? AND kind='action' AND status IN ('active','paused','executing')",[&id])?;
        for v in existing{
            let data:Value=serde_json::from_str(s(&v["payload"])).unwrap_or_default();
            if data["scenario"]==name&&data["action"]==action&&data["delayed"]==true{
                return Ok(format!("«{name}», {label} уже запланировано на {}.",local::stamp(v["due"].as_f64().unwrap_or_default(),tz)));
            }
        }
        let due=now()+delay;
        let payload=json!({"action":action,"scenario":name,"delayed":true});
        tx.execute("INSERT INTO jobs(device,kind,label,due,payload,created) VALUES(?,'action',?,?,?,?)",params![id,format!("{name}: {label}"),due,payload.to_string(),now()])?;
        tx.commit()?;
        Ok(format!("«{name}», {label} запланировано на {}.",local::stamp(due,tz)))
    }).await
}
pub async fn run(app: &App, u: User, label: &str) -> Reply {
    let label = short(&label.trim().to_lowercase(), 80);
    let home = u.home.clone();
    let scene = app
        .db
        .run(move |db| {
            u.require(db)?;
            let scenes = db::setting(db, &u.home, "custom_scenarios")?;
            scenes
                .as_array()
                .and_then(|v| v.iter().find(|v| s(&v["label"]).to_lowercase() == label))
                .cloned()
                .ok_or_else(|| reject(404, "Сценарий не найден"))
        })
        .await?;
    let replies = perform(app, home, scene).await?;
    Ok(response(json!({"ok":true,"replies":replies})))
}
pub async fn voice(app: &App, home: &str, t: &str) -> Reply<Option<String>> {
    let name = match t {
        "покажи сценарии" | "мои сценарии" | "какие есть сценарии" => {
            None
        }
        _ => {
            if let Some(v) = t
                .strip_prefix("запусти сценарий ")
                .or_else(|| t.strip_prefix("включи сценарий "))
            {
                Some(v)
            } else {
                return Ok(None);
            }
        }
    };
    let id = home.to_owned();
    let data = app
        .db
        .run(move |db| Ok(db::setting(db, &id, "custom_scenarios")?))
        .await?;
    let list = data.as_array().map(Vec::as_slice).unwrap_or_default();
    let Some(name) = name else {
        let names = list
            .iter()
            .map(|r| s(&r["label"]))
            .collect::<Vec<_>>()
            .join(", ");
        return Ok(Some(if names.is_empty() {
            "Нет сохранённых сценариев.".into()
        } else {
            format!("Сценарии: {names}.")
        }));
    };
    let matches = list
        .iter()
        .filter(|r| local::normal(s(&r["label"])) == name)
        .collect::<Vec<_>>();
    let [scene] = matches.as_slice() else {
        return Ok(Some("Уточни точное название сценария.".into()));
    };
    Ok(Some(
        perform(app, home.to_owned(), (*scene).clone())
            .await?
            .join(" "),
    ))
}
async fn perform(app: &App, home: String, scene: Value) -> Reply<Vec<String>> {
    let mut replies = vec![];
    let name = s(&scene["label"]);
    for a in scene["actions"].as_array().ok_or_else(invalid)? {
        let action = s(a);
        if let Some(delay) = scene["delays"][action].as_f64() {
            replies.push(
                schedule(app, home.clone(), action.to_owned(), name.to_owned(), delay).await?,
            );
        } else {
            match devices::execute(app, &home, action, &Value::Null).await {
                Ok(reply) => replies.push(reply),
                Err(_) => {
                    replies.push(format!("«{name}» не завершён. Проверь устройство."));
                    break;
                }
            }
        }
    }
    Ok(replies)
}
pub async fn dispatch(app: &App) -> Reply<()> {
    let next=app.db.run(move|db|{
        let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let next=db::rows(&tx,"SELECT * FROM jobs WHERE kind IN ('action','briefing','weekly','evening','condition') AND status='active' AND due<=? ORDER BY due LIMIT 1",[now()])?.pop();
        if let Some(ref job)=next&&job["kind"]!="condition"{
            tx.execute("UPDATE jobs SET status='executing' WHERE id=?",[int(&job["id"])])?;
        }
        tx.commit()?;Ok(next)
    }).await?;
    let Some(item) = next else { return Ok(()) };
    let mut p: Value = serde_json::from_str(s(&item["payload"])).unwrap_or_default();
    let out = match s(&item["kind"]) {
        "condition" => match condition(app, &item, &mut p).await? {
            Some(result) => result,
            None => return Ok(()),
        },
        "action" => devices::execute(app, s(&item["device"]), s(&p["action"]), &p).await,
        kind => agenda::report(app, s(&item["device"]), kind).await,
    };
    let tz = jobs::zone(app);
    app.db
        .run(move |db| {
            let tx = db.transaction()?;
            let recur: Value = serde_json::from_str(s(&item["recurrence"])).unwrap_or_default();
            let due = item["due"].as_f64().unwrap_or_default();
            let (status, at) = if out.is_err() {
                ("failed", due)
            } else if recur.as_object().is_some_and(|o| !o.is_empty()) {
                jobs::repeat(due, &recur, now(), tz).map_or(("done", due), |d| ("active", d))
            } else {
                ("done", due)
            };
            if tx.execute(
                "UPDATE jobs SET status=?,due=? WHERE id=? AND status='executing'",
                params![status, at, int(&item["id"])],
            )? == 1
            {
                tx.execute(
                    "INSERT INTO events(device,kind,title,ts) VALUES(?,?,?,?)",
                    params![
                        s(&item["device"]),
                        if out.is_ok() {
                            "job_done"
                        } else {
                            "job_failed"
                        },
                        s(&item["label"]),
                        now()
                    ],
                )?;
                let text = out.unwrap_or_else(|_| {
                    format!(
                        "Не удалось выполнить задание «{}». Проверь устройство.",
                        s(&item["label"])
                    )
                });
                jobs::enqueue(&tx, s(&item["device"]), &text, None)?;
            }
            tx.commit()?;
            Ok(())
        })
        .await
}
#[test]
fn preview_only() {
    let rows = parse("не включай телевизор, затем через пять минут помой всю квартиру");
    assert!(rows[0]["action"].is_null());
    assert_eq!(rows[1]["action"], "vacuum_mop_all");
    assert_eq!(rows[1]["delay_s"], 300);
}

pub fn recover(db: &Connection) -> Result<()> {
    let at = now();
    for row in db::rows(
        db,
        "SELECT id,kind,label,device,status,payload FROM jobs WHERE status='executing' OR (kind='action' AND status IN ('active','paused') AND due<?)",
        [at],
    )? {
        let mut payload: Value = serde_json::from_str(s(&row["payload"])).unwrap_or_default();
        let label = s(&row["label"]);
        let note = if row["status"] == "executing" {
            format!("Сервер перезапустился во время задания «{label}». Проверь устройство.")
        } else if payload["delayed"] == true {
            payload["missed_downtime"] = json!(true);
            format!("Во время простоя пропущен шаг «{label}». Команда не отправлялась.")
        } else {
            continue;
        };
        db.execute(
            "UPDATE jobs SET status='failed',payload=? WHERE id=?",
            params![payload.to_string(), int(&row["id"])],
        )?;
        jobs::enqueue(db, s(&row["device"]), &note, None)?;
    }
    db.execute("UPDATE plans SET status='failed',updated=? WHERE id IN(SELECT plan_id FROM plan_steps WHERE status='running')",[at])?;
    db.execute("UPDATE plan_steps SET status='unknown',result='Проверь устройство после перезапуска' WHERE status='running'",[])?;
    Ok(())
}
#[test]
fn restart_does_not_reissue_actions() -> Result<()> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(schema::CREATE)?;
    db.execute("INSERT INTO jobs(device,kind,status,due,label,payload,created) VALUES('test','action','active',1,'delayed',?,0)",[json!({"delayed":true}).to_string()])?;
    db.execute("INSERT INTO jobs(device,kind,status,due,label,created) VALUES('test','action','executing',1,'inflight',0)",[])?;
    recover(&db)?;
    recover(&db)?;
    assert_eq!(
        db::rows(&db, "SELECT id FROM jobs WHERE status='failed'", [])?.len(),
        2
    );
    assert_eq!(db::rows(&db, "SELECT token FROM outbox", [])?.len(), 2);
    Ok(())
}

// Observe a transition. An idle robot, a disconnected screen and a library
// view cannot establish that the requested operation has finished.
#[derive(PartialEq, Debug)]
enum Observation {
    Wait,
    Complete,
    Notify(&'static str),
}
fn observe(p: &mut Value, state: &Value, t: f64) -> Observation {
    match s(&p["condition"]) {
        "vacuum_done" => {
            let start = p["created_at"].as_f64().unwrap_or(t);
            if t - start > 21600. {
                return Observation::Notify(if p["seen_running"] == true {
                    "Пылесос не вернулся на базу за шесть часов. Проверь его."
                } else {
                    "Пылесос так и не поехал убирать. Напоминание снято."
                });
            }
            let status = s(&state["state"]).to_lowercase();
            if plans::cleaning(&status) {
                p["seen_running"] = json!(true);
            }
            if p["seen_running"] == true {
                if status.contains("error") || status.contains("ошиб") {
                    return Observation::Notify("Пылесос сообщил об ошибке. Проверь устройство.");
                }
                if status != "idle"
                    && (plans::docked(&status)
                        || status.contains("на заряд")
                        || status.contains("заряжается"))
                {
                    return Observation::Complete;
                }
            }
        }
        "episode_end" if state.is_object() && p["item_id"].is_string() => {
            let item = &state["NowPlayingItem"];
            if item["Id"] == p["item_id"] {
                let duration = int(&item["RunTimeTicks"]).max(int(&p["runtime"]));
                let position = int(&state["PlayState"]["PositionTicks"]);
                if position > 0 && (1..=300000000).contains(&duration.saturating_sub(position)) {
                    p["near_end"] = json!(true);
                }
            } else if p["near_end"] == true {
                return Observation::Complete;
            }
        }
        _ => {}
    }
    Observation::Wait
}
async fn condition(app: &App, job: &Value, p: &mut Value) -> Reply<Option<Result<String>>> {
    let status = match s(&p["condition"]) {
        "vacuum_done" => devices::vacuum(app, "status", &Value::Null).await,
        "episode_end" => emby::active(app).await,
        _ => Err(anyhow::anyhow!("unsupported condition")),
    }
    .unwrap_or_default();
    let observed = observe(p, &status, now());
    let (id, raw, prev) = (
        int(&job["id"]),
        p.to_string(),
        s(&job["payload"]).to_owned(),
    );
    let wait = observed == Observation::Wait;
    let claimed=app.db.run(move|db|{
        let n=db.execute("UPDATE jobs SET status=?,due=?,payload=? WHERE id=? AND status='active' AND kind='condition' AND payload=?",
            params![if wait{"active"}else{"executing"},now()+15.,raw,id,prev])?;
        Ok(n==1)
    }).await?;
    if !claimed || wait {
        return Ok(None);
    }
    Ok(Some(if let Observation::Notify(text) = observed {
        Ok(text.into())
    } else if s(&p["action"]).is_empty() {
        Ok(format!("Напоминаю: {}.", s(&job["label"])))
    } else {
        devices::execute(app, s(&job["device"]), s(&p["action"]), p).await
    }))
}
#[test]
fn require_start_and_finish() {
    let mut p = json!({"condition":"vacuum_done"});
    let check = |v: &mut Value, state: &str| observe(v, &json!({"state":state}), 5.);
    assert_eq!(check(&mut p, "charging"), Observation::Wait);
    assert_eq!(check(&mut p, "cleaning"), Observation::Wait);
    assert_eq!(check(&mut p, "idle"), Observation::Wait);
    assert_eq!(check(&mut p, "docked"), Observation::Complete);
    let mut p = json!({"condition":"episode_end","item_id":"1"});
    let end = json!({"NowPlayingItem":{"Id":"2"}});
    assert_eq!(observe(&mut p, &end, 0.), Observation::Wait);
    let playing = json!({"NowPlayingItem":{"Id":"1","RunTimeTicks":800000000},"PlayState":{"PositionTicks":790000000}});
    assert_eq!(observe(&mut p, &playing, 0.), Observation::Wait);
    assert_eq!(observe(&mut p, &Value::Null, 0.), Observation::Wait);
    assert_eq!(observe(&mut p, &end, 0.), Observation::Complete);
}
