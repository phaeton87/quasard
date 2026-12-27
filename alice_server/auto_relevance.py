# CPython signatures, imports and data for rust/memory/src/auto_relevance.rs.
"""Offline relevance for already authorised, current auto-memories of one speaker.

No DB, model or cache. A recommendation may use a related interest, but an
explicit lookup must cover the named subject. Neither API authorises edits.
"""
from __future__ import annotations
import re
from .memory import _stem, normalize, tokens  # noqa: F401 - exported to Rust
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust

def _make__lookup_callback(_env):

    def callback(item):
        return _rust.run('auto_relevance._lookup_callback', globals(), locals(), _env)
    return callback

def _aliases(*groups, stem=False):
    return _rust.run('auto_relevance._aliases', globals(), locals())
_FORMS = _aliases('чай чаю чая чае чаем', 'цветок цветы цветов цветами цветах цветам цветочки', 'пес пса псу псом псе', 'котенок котенка котенку котенком котенке')
_SYNONYMS = _aliases('кино фильм кинофильм', 'хоррор ужасы ужастик', 'фантастика фантастический', 'полка полок полочка', 'путешествие путешествием поездка поездок', 'отпуск отдых отдыха каникулы', 'плавание плаванием', 'машина автомобиль авто', 'хобби увлечение увлечением', 'собака пес', stem=True)

def _root(word):
    return _rust.run('auto_relevance._root', globals(), locals())

def _roots(phrase):
    return _rust.run('auto_relevance._roots', globals(), locals())
_THEMES = {'watch': _roots('кино сериал мультфильм аниме фантастика фэнтези ужастик комедия боевик мелодрама триллер детектив драма'), 'read': _roots('книга литература роман читать чтение фантастика фэнтези детектив'), 'food': _roots('блюдо еда кухня завтрак обед ужин мясо рыба курица говядина свинина овощи морепродукты грибы паста пицца суши роллы рис суп борщ салат сыр картошка картофель макароны пельмени плов блины острое сладкое лук чеснок оливки кинза брокколи гречка'), 'travel': _roots('отпуск путешествие море пляж горы поход туризм путешествовать путешествую отдыхать кемпинг'), 'hobby': _roots('хобби увлекаюсь занимаюсь интересуюсь фотография рыбалка плавание гитара велосипед шахматы рисование настолки спорт бег'), 'project': _roots('сделать собрать написать создать разработать обустроить построить смастерить реализовать повесить установить')}
_BOOKS = _roots('читать книга литература чтение роман')
_SCREEN = _roots('смотреть кино сериал мультфильм')
_REQUESTS = {'watch': '(?:(?:какой|какое|какие|хороший|интересный|новый) )?(?:фильм|кино|сериал|фильмы)(?: (?:мне )?посмотреть)?|что (?:бы |мне |посоветуешь |интересного )?посмотреть(?: в кино| из фильмов)?', 'read': '(?:(?:какую|интересную) )?книгу(?: почитать)?|что почитать', 'food': 'что (?:бы |вкусного |посоветуешь )?(?:приготовить|сготовить|сварить|поесть|съесть|заказать)(?: на (?:завтрак|обед|ужин)| к (?:завтраку|обеду|ужину))?|блюдо|рецепт', 'travel': '(?:где|как) (?:отдохнуть|провести отпуск)|куда (?:поехать|съездить|поехать отдыхать|отправиться)(?: в отпуск)?', 'hobby': 'чем (?:заняться|себя занять)(?: в свободное время)?|(?:какое )?хобби(?: выбрать| попробовать)?|чем я увлекаюсь|какое у меня хобби|мои увлечения', 'project': 'какой проект (?:продолжить|начать)|над чем (?:поработать|я работаю)|чем заняться по проекту'}
_GENERAL = re.compile('(?:(?:алиса|а|ну|мне|подскажи|посоветуй|порекомендуй|подбери|предложи|пожалуйста) )*(?:' + '|'.join((f'(?P<{name}>{words})' for name, words in _REQUESTS.items())) + ')(?: (?:сегодня|завтра|вечером|летом|зимой|на выходных|на вечер|сейчас|пожалуйста))*')
_FILLERS = frozenset('моем моему моим моими нашими своих свой своего своей чем чьим кого ком'.split())
_ADVICE = frozenset('алиса посоветуй посоветуешь порекомендуй предложи помоги стоит лучше сделать приготовить готовить сварить\n    заварить заваривать выбрать подобрать позаботиться занять развлечь играть кормить покормить ухаживать зовут\n    назвать подарить придумать развить реализовать продолжить закончить построить собрать начать искать купить\n    посмотреть почитать вкусно рецепт сегодня завтра вечером сейчас интересного нового попробовать хочу по поводу\n    такой такая такое известно правильно'.split())
_WEAK = _roots('любимый любить люблю предпочитаю нравится решил планирую умею занимаюсь увлекаюсь сделать хочу время день вечер год месяц место вопрос очень больше меньше лучше нибудь любой самый разные обычно часто без не')

def _related(theme, row, roots):
    return _rust.run('auto_relevance._related', globals(), locals())

def _negated(text):
    return _rust.run('auto_relevance._negated', globals(), locals())

def _lookup(rows, text, limit, *, explicit):
    return _rust.run('auto_relevance._lookup', globals(), locals())

def select(rows: list[dict], text: str, *, limit=3) -> list[dict]:
    """Relevant material for a new utterance, including general recommendation requests."""
    return _rust.run('auto_relevance.select', globals(), locals())

def matches(rows: list[dict], topic: str, *, limit=10) -> list[dict]:
    """Read-only search for a named subject. Never infer matches from an unrelated shared category."""
    return _rust.run('auto_relevance.matches', globals(), locals())
_GENRES = {alias: canonical for canonical, aliases in (('science fiction', 'sci-fi|sci fi|science-fiction|фантастика|научная фантастика'), ('horror', 'ужасы|хоррор|ужастики|фильмы ужасов'), ('comedy', 'комедии|комедия'), ('drama', 'драмы|драма'), ('action', 'боевики|боевик|экшн'), ('animation', 'мультфильмы|мультфильм|анимация|мультики'), ('thriller', 'триллеры|триллер'), ('mystery', 'детективы|детектив'), ('adventure', 'приключения'), ('fantasy', 'фэнтези|фентези'), ('romance', 'мелодрамы|мелодрама'), ('anime', 'аниме'), ('history', 'история|исторические фильмы'), ('documentary', 'документальный|документальные фильмы')) for alias in (canonical, *aliases.split('|'))}

def _genres(item):
    return _rust.run('auto_relevance._genres', globals(), locals())

def ranked_movies(items, rows, *, requested=''):
    """Stable partition by stated genre preferences after manual title exclusions."""
    return _rust.run('auto_relevance.ranked_movies', globals(), locals())
