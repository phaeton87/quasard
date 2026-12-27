//! One pending question per speaker. Never transfer an answer to a panel
//! session or execute a dictated title as a device command.
use super::*;
use std::time::Instant;
#[derive(Default)]
pub struct Questions(Mutex<HashMap<String, (Instant, Question)>>);
#[derive(PartialEq, Debug)]
enum Question {
    Confirm(String),
    Suggested(String, String),
    Text(&'static str),
    Time(String),
    Label(String),
}
impl Questions {
    fn ask(&self, id: &str, next: Question) {
        let mut map = self.0.lock().unwrap();
        map.retain(|_, (t, _)| t.elapsed() < Duration::from_secs(90));
        map.insert(id.into(), (Instant::now(), next));
    }
    pub fn suggest(&self, id: &str, session: &str, command: String) -> String {
        let prompt = format!("Я поняла так. «{command}». Выполнить?");
        self.ask(id, Question::Suggested(session.to_owned(), command));
        prompt
    }
    #[cfg(test)]
    pub fn take(&self, id: &str, text: &str) -> String {
        self.take_on(id, "", text)
    }
    pub fn take_on(&self, id: &str, session: &str, text: &str) -> String {
        let t = local::normal(text);
        let pending = self
            .0
            .lock()
            .unwrap()
            .remove(id)
            .filter(|(at, _)| at.elapsed() < Duration::from_secs(90));
        if matches!(
            t.as_str(),
            "отмена"
                | "отмени"
                | "забудь"
                | "не надо"
                | "нет"
                | "ничего"
                | "передумал"
                | "передумала"
        ) {
            if pending.is_some() {
                return "отмени вопрос".into();
            }
            return t;
        }
        if matches!(
            t.as_str(),
            "стоп"
                | "stop"
                | "хватит"
                | "замолчи"
                | "остановись"
                | "тихо"
                | "молчи"
                | "закончи разговор"
        ) {
            return "стоп".into();
        }
        let Some((at, q)) = pending else {
            return t;
        };
        match q {
            Question::Suggested(bound, command) => {
                if bound == session
                    && at.elapsed() < Duration::from_secs(45)
                    && !text.contains('?')
                    && matches!(
                        t.as_str(),
                        "да" | "выполни" | "подтверждаю" | "да выполни" | "да, выполни"
                    )
                {
                    command
                } else {
                    t
                }
            }
            Question::Confirm(request) => {
                if !text.contains('?')
                    && matches!(
                        t.as_str(),
                        "да" | "да, поставь" | "да поставь" | "поставь" | "подтверждаю"
                    )
                {
                    request
                } else {
                    t
                }
            }
            Question::Text(verb) => format!("{verb} {t}"),
            Question::Label(original) => format!("{original} {t}"),
            Question::Time(original) => {
                if [
                    "включи ",
                    "выключи ",
                    "напомни ",
                    "поставь ",
                    "добавь ",
                    "запиши ",
                    "заведи ",
                ]
                .iter()
                .any(|v| t.starts_with(v))
                {
                    return t;
                }
                if original.starts_with("напомни") {
                    let title = original
                        .trim_start_matches("напомни")
                        .trim_start()
                        .trim_start_matches("мне ");
                    format!("напомни {t} {title}")
                } else {
                    let kind = if original.contains("таймер") {
                        "таймер"
                    } else {
                        "будильник"
                    };
                    let day = if original.contains("завтра") && !t.contains("завтра") {
                        "завтра "
                    } else {
                        ""
                    };
                    format!("поставь {kind} {day}{t}")
                }
            }
        }
    }
    pub fn prompt(&self, id: &str, t: &str) -> Option<String> {
        if let Some(request) = spoken::offer(t) {
            let message = format!("Поставить {request}?");
            self.ask(id, Question::Confirm(request));
            return Some(message);
        }
        let (question, verb) = match t {
            "запиши заметку" | "создай заметку" | "добавь заметку" | "запиши в заметки" => {
                ("Что записать в заметку?", "запиши заметку")
            }
            "добавь в покупки" | "добавь в список покупок" => {
                ("Что добавить в покупки?", "добавь в покупки")
            }
            "создай задачу" | "добавь задачу" | "добавь в дела" => {
                ("Что добавить в дела?", "добавь в дела")
            }
            "запомни" => ("Что запомнить?", "запомни"),
            "отмени вопрос" => return Some("Отменила.".into()),
            _ => return None,
        };
        self.ask(id, Question::Text(verb));
        Some(question.into())
    }
    pub fn after(&self, id: &str, t: &str, answer: &str) {
        match answer {
            "О чём напомнить?" => self.ask(id, Question::Label(t.into())),
            "Уточни время." => self.ask(id, Question::Time(spoken::canonical(t))),
            _ => {}
        }
    }
}
#[test]
fn scoped_single_use() {
    let pending = Questions::default();
    pending.suggest("A", "s1", "выключи телевизор".into());
    assert_eq!(pending.take_on("A", "s2", "да"), "да");
    pending.suggest("A", "s1", "выключи телевизор".into());
    assert_eq!(pending.take_on("A", "s1", "да"), "выключи телевизор");
    assert_eq!(pending.take_on("A", "s1", "да"), "да");
    assert!(pending.prompt("A", "запиши заметку").is_some());
    assert_eq!(pending.take("B", "Включи телевизор."), "включи телевизор");
    assert_eq!(
        pending.take("A", "Включи телевизор."),
        "запиши заметку включи телевизор"
    );
    assert_eq!(pending.take("A", "Включи телевизор."), "включи телевизор");
    pending.after("A", "напомни позвонить", "Уточни время.");
    assert_eq!(
        pending.take("A", "через час"),
        "напомни через час позвонить"
    );
    pending.after("A", "напомни через час", "О чём напомнить?");
    assert_eq!(pending.take("A", "Не надо."), "отмени вопрос");
    assert_eq!(pending.take("A", "STOP!"), "стоп");
}
