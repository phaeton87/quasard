"""Извлечение из одной исходной реплики пользователя, до нормализации ASR.

Ничего не хранит. Каждую часть высказывания нужно распознать целиком, в том
числе отброшенную просьбу о рекомендации. Неизвестное продолжение может
быть оговоркой, запретом на запись, чужой речью или приватными данными.
"""

import re

__all__ = ["extract", "safe_turn", "movie_preference"]

_ALPHABET = re.compile(r"[а-яА-ЯёЁ ,.;:!?–—-]+")
_INTRO = re.compile(
    r"(?:алиса|слушай|знаешь|кстати|к слову|если честно|честно говоря|между прочим|"
    r"на самом деле|вообще(?:[- ]то)?|нет|ну|а еще|а вот|а)[, ]+"
)
# A question mark only belongs to an independently recognized advice request.
_ADVICE = re.compile(
    r"(?:[,.;!] *| +)(?:а )?(?:посоветуй|порекомендуй|подскажи|что (?:посоветуешь|порекомендуешь)|"
    r"что (?:посмотреть|послушать|почитать)|какой фильм посоветуешь)\b"
)
_ADVICE_WORDS = frozenset(
    """
    мне нам пожалуйста что что-нибудь что-то нибудь то как какой какую какие еще из на для
    посмотреть почитать послушать выбрать бы можно сегодня вечером вечер выходные
    похожее похожий похожую интересное интересный интересную хорошее хороший хорошую новое новый новую
    нового интересного похожего классный классное легкое лучше сейчас пару в этом жанре таком же духе
    фильм кино сериал книгу книги музыку фильмы сериалы трек песню детектив комедию фантастику этого жанра
""".split()
)
_NEXT = re.compile(
    r"(?<!по утрам)(?:[,.;!] *| +)(?:(?:а|и|но)(?: еще)? )?(?=(?:я|мне|мой|моя|мое|у меня) )"
    r"|(?:[,.;!] *| +)(?:и|а|но) (?=(?:не )?(?:люблю|предпочитаю|обожаю) )"
)


# Canonical topic names are stable across case endings and opposite preferences.
def _topics(*groups):
    return {word: forms[0] for forms in (g.split("|") for g in groups) for word in forms}


_GENRES = _topics(
    "фантастика|фантастику",
    "научная фантастика|научную фантастику",
    "фэнтези|фентези",
    "ужасы|ужастики|хорроры|фильмы ужасов",
    "комедии|комедия|комедию",
    "детективы|детектив",
    "триллеры|триллер",
    "боевики|боевик",
    "приключения",
    "драмы|драма|драму",
    "мелодрамы|мелодрама|мелодраму",
    "аниме",
    "мультики|мультфильмы",
    "исторические фильмы",
    "документальные фильмы",
    "фильмы про космос|кино про космос",
    "фильмы про науку",
    "сериалы",
    "кино|фильмы",
    "книги",
    "аудиокниги",
    "научпоп",
)
_MUSIC = _topics(
    "рок|рок-музыку|рок музыку|рок-музыка",
    "джаз",
    "поп|поп-музыку|поп музыку",
    "классика|классику|классическая музыка|классическую музыку",
    "блюз",
    "русский рок",
    "хард-рок",
    "рэп",
    "метал",
    "электронная музыка|электронную музыку",
    "музыка|музыку",
    "подкасты",
)
_FOOD = _topics(
    "пицца|пиццу",
    "паста|пасту",
    "картошка|картошку",
    "грибы",
    "рыба|рыбу",
    "мясо",
    "шоколад",
    "яблоки",
    "бананы",
    "мороженое",
    "суши",
    "роллы",
    "оливки",
    "лук",
    "кинза|кинзу",
    "брокколи",
    "чеснок",
    "сыр",
    "суп",
    "борщ",
    "пельмени",
    "рис",
    "гречка|гречку",
    "курица|курицу",
    "котлеты",
    "плов",
    "блины",
    "острое|острая еда|острую еду",
    "сладкое",
    "итальянская кухня|итальянскую кухню",
)
_SPORTS = _topics(
    "велосипед|кататься на велосипеде",
    "футбол",
    "хоккей",
    "теннис",
    "волейбол",
    "шахматы|играть в шахматы",
    "плавание|плавать",
    "бег|бегать",
    "лыжи|кататься на лыжах",
)
_HOBBIES = _SPORTS | _topics(
    "фотография|фотографией|фотографировать",
    "астрономия|астрономией",
    "рыбалка|рыбалкой|рыбачить",
    "настольные игры|настольными играми|настолки|настолками|играть в настольные игры",
    "музыка|музыкой",
    "рисование|рисованием|рисовать",
    "живопись|живописью",
    "чтение|чтением|читать",
    "путешествия|путешествиями|путешествовать",
    "программирование|программированием|программировать",
    "электроника|электроникой",
    "садоводство|садоводством",
    "кулинария|кулинарией|готовить",
    "моделирование|моделированием",
    "столярное дело|столярным делом",
    "походы|походами|ходить в походы",
    "вязание|вязанием|вязать",
    "гитара|играть на гитаре|игра на гитаре|игрой на гитаре",
    "пианино|играть на пианино|игра на пианино",
    "шахматы|шахматами",
    "плавание|плаванием",
    "футбол|футболом|играть в футбол",
    "хоккей|хоккеем",
    "теннис|теннисом",
    "бег|бегом",
    "велосипед|велоспорт|велоспортом",
    "спорт|спортом",
    "робототехника|робототехникой",
)
_COLORS = frozenset(
    """
    красный оранжевый желтый зеленый голубой синий фиолетовый розовый черный белый
    серый бирюзовый коричневый бежевый сиреневый бордовый темно-синий темно-зеленый
""".split()
)
_FAVORITES = {
    "мой любимый цвет": ("цвет", _COLORS),
    "мой любимый жанр": ("жанр", _GENRES | _MUSIC),
    "мой любимый жанр кино": ("жанр кино", _GENRES),
    "мой любимый жанр фильмов": ("жанр кино", _GENRES),
    "мой любимый жанр книг": ("жанр книг", _GENRES),
    "мой любимый жанр музыки": ("жанр музыки", _MUSIC),
    "моя любимая музыка": ("жанр музыки", _MUSIC),
    "мой любимый вид спорта": ("вид спорта", _SPORTS),
    "мое любимое блюдо": ("блюдо", _FOOD),
    "моя любимая еда": ("блюдо", _FOOD),
    "мое любимое время года": ("время года", {"лето", "зима", "весна", "осень"}),
    "мой любимый напиток": ("напиток", {"чай", "кофе", "какао", "капучино", "латте", "эспрессо", "зеленый чай", "черный чай"}),
}

_TASTE = re.compile(
    r"(?:(?:я )?(?:(?:обычно|всегда|теперь|больше всего|больше|очень|совсем|особенно|просто|с детства) )?"
    r"(?:люблю|не люблю|предпочитаю|обожаю|терпеть не могу|не выношу|ненавижу)|"
    r"мне (?:(?:больше всего|больше|очень|совсем|особенно|теперь) )?(?:не )?(?:нравится|нравятся|по душе)) (.+)"
)
_DRINK = re.compile(
    r"(?:только )?(?:(?:черный|зеленый|крепкий|травяной|горячий) )?"
    r"(кофе|чай|какао|капучино|латте|эспрессо)"
    r"(?: (?:только )?(?:без сахара(?: и молока)?|с сахаром|без молока|с молоком|с лимоном|со сливками|"
    r"без кофеина|с медом|с молоком (?:и |но )?без сахара|без сахара с молоком))?"
)
_LEISURE = _topics(
    "море|отдыхать у моря|отдыхать на море|отдых на море",
    "горы|отдыхать в горах|отдых в горах",
    "активный отдых",
    "прогулки|гулять",
    "кошки|кошек|котов",
    "собаки|собак",
)
_SUBJECTS = _GENRES | _MUSIC | _FOOD | _HOBBIES | _LEISURE | {f"{c} цвет": f"{c} цвет" for c in _COLORS}
_ACTIVITIES = {"смотреть": _GENRES | _SPORTS, "читать": _GENRES, "слушать": _MUSIC, "есть": _FOOD}
_HOBBY = re.compile(r"(?:мое (?:главное )?(?:хобби|увлечение)(?: это)?|я (?:давно )?(?:увлекаюсь|занимаюсь|интересуюсь)) (.+)")
_PET = re.compile(r"у меня (?:дома )?(?:есть|живет) (кот|кошка|котенок|пес|собака|щенок|попугай|хомяк|кролик)(?: (?:по кличке )?([а-я]+))?")
# ASR has no reliable capitalization. Never accept an arbitrary extra word as a name.
_PET_NAMES = frozenset(
    """
    барсик мурка муся мурзик пушок рыжик симба дымок васька кузя черныш снежок
    марсик марс маркиз матроскин багира буся боня леопольд кекс персик филя
    шарик тузик бим рекс джек граф бобик ричи альма лайка белка стрелка луна кеша
""".split()
)

_IDEA = re.compile(r"(?:у меня (?:есть |появилась )?(?:такая )?идея|моя идея|мне пришла (?:в голову )?идея|я придумал[а]?) (.+)")
_DECIDED = re.compile(r"я (?:(?:твердо |окончательно |точно )?решил[а]?|планирую|собираюсь|намерен[а]?) (.+)")
_PERIOD = r"(?:в (?:этом|следующем) (?:году|месяце)|летом|зимой|весной|осенью|на выходных|по выходным|каждый день)"
_PROJECT = re.compile(
    r"(?:сделать|собрать|построить|установить|повесить|смастерить|купить) "
    r"(?:(?:новую|новый|книжную|деревянную) )?(?:полку|полки|стеллаж|шкаф|стол|книжный шкаф|верстак|скворечник|теплицу)"
    r"(?: (?:для книг|из дерева|на стену|в кабинет|в кабинете|на кухню|на кухне|на балконе|в гараже|на даче|в гостиной)){0,2}"
)
_GOAL = re.compile(
    r"(?:научиться|начать|продолжить) (?:играть на (?:гитаре|пианино|барабанах)|плавать|готовить|рисовать|"
    r"фотографировать|программировать|бегать(?: по утрам)?|читать больше|играть в шахматы|кататься на лыжах)|"
    r"(?:начать )?(?:выучить|учить|изучать|освоить) (?:английский|испанский|французский|немецкий|японский)(?: язык)?"
)
# A destination is allowed only in a travel plan, never as a residence or address.
_TRAVEL = re.compile(
    r"(?:поехать|съездить|отправиться)(?: в отпуск)? (?:на (?:море|дачу|алтай|байкал|кавказ)|"
    r"в (?:горы|поход|сочи|карелию|петербург|санкт-петербург|казань|турцию|италию))|"
    r"провести отпуск (?:на (?:море|даче|алтае|байкале|кавказе)|в (?:горах|сочи|карелии|петербурге|санкт-петербурге|казани|турции|италии))"
)


def _fold(phrase):
    return re.sub(r" *[—–:] *| +- +", " ", phrase.lower().replace("ё", "е"))


def _favorite(t):
    for prefix, (name, values) in _FAVORITES.items():
        if t.startswith(prefix + " "):
            value = t[len(prefix) + 1 :].removeprefix("теперь ").removeprefix("это ")
            if value in values:
                return name, value
    return None


def movie_preference(text: str) -> tuple[str, bool] | None:
    """Read a single saved taste, without inferring cinema preferences from books."""
    if not isinstance(text, str) or not 1 <= len(text) <= 160:
        return None
    t = _fold(text)
    if m := _TASTE.fullmatch(t):
        genre = _GENRES.get(m[1].removeprefix("смотреть "))
        positive = not re.search(r"\b(?:не|ненавижу)\b", t[: m.start(1)])
    elif (favorite := _favorite(t)) and favorite[0] in ("жанр", "жанр кино"):
        genre = _GENRES.get(favorite[1])
        positive = True
    else:
        return None
    if not genre or genre in ("книги", "аудиокниги", "кино", "сериалы", "научпоп"):
        return None
    return genre, positive


def _identify(t):
    """Classify an entire folded clause. No search for facts embedded in prose."""
    if favorite := _favorite(t):
        return "preference", "favorite:" + favorite[0]

    if m := _TASTE.fullmatch(t):
        subject = m[1]
        if drink := _DRINK.fullmatch(subject.removeprefix("пить ")):
            return "preference", "taste:" + drink[1]
        verb, _, obj = subject.partition(" ")
        key = _SUBJECTS.get(subject) or _ACTIVITIES.get(verb, {}).get(obj)
        if key:
            # A taste in books need not carry over to films of the same genre.
            return "preference", ("taste:читать:" if verb == "читать" else "taste:") + key
    if m := re.fullmatch(r"(я (?:всегда |обычно |теперь |по утрам )?|по утрам я )пью (.+)", t):
        if (drink := _DRINK.fullmatch(m[2])) and (m[1] != "я " or " " in m[2]):
            return "preference", "taste:" + drink[1]

    if m := re.fullmatch(r"(?:моего|мою) (кота|кошку|пса|собаку|попугая|хомяка|кролика) зовут ([а-я]+)", t):
        if m[2] in _PET_NAMES:
            noun = {"кошку": "кошка", "пса": "пес", "собаку": "собака", "попугая": "попугай"}.get(m[1], m[1][:-1])
            return "fact", f"pet:{noun}:{m[2]}"
    if m := _PET.fullmatch(t):
        if not m[2] or m[2] in _PET_NAMES:
            return "fact", "pet:" + m[1] + (":" + m[2] if m[2] else "")
    if (m := _HOBBY.fullmatch(t)) and m[1] in _HOBBIES:
        return "fact", "hobby:" + _HOBBIES[m[1]]
    if t.startswith("я играю "):
        activity = "играть " + t.removeprefix("я играю ")
        if activity in _HOBBIES:
            return "fact", "hobby:" + _HOBBIES[activity]

    goal = t.removeprefix("я хочу ")
    if goal != t and _GOAL.fullmatch(goal):
        return "idea", "idea:" + goal
    idea = _IDEA.fullmatch(t)
    if m := idea or _DECIDED.fullmatch(t):
        action = re.sub(rf"^{_PERIOD} | {_PERIOD}$", "", m[1], count=1)
        kind = "idea" if idea else "decision"
        if _PROJECT.fullmatch(action) or _GOAL.fullmatch(action) or _TRAVEL.fullmatch(action):
            return kind, kind + ":" + ("отпуск" if "отпуск" in action else action)
    return None


def extract(text: str) -> list[dict]:
    """Return at most two independent, short statements from one raw user turn."""
    if not isinstance(text, str) or not 1 <= len(text) <= 400 or not _ALPHABET.fullmatch(text):
        return []
    raw = " ".join(text.split())
    folded = raw.lower().replace("ё", "е")
    # Only Russian letters are admitted above. Folding preserves string offsets.
    if advice := _ADVICE.search(folded):
        tail = folded[advice.end() :].removesuffix("?").rstrip(".!")
        if not set(tail.replace(",", " ").split()) <= _ADVICE_WORDS:
            return []
        raw, folded = raw[: advice.start()], folded[: advice.start()]
    for _ in range(3):
        intro = _INTRO.match(folded)
        if not intro:
            break
        raw, folded = raw[intro.end() :], folded[intro.end() :]
    raw = raw.removesuffix(".").removesuffix("!").strip()
    rows = {}
    start = 0
    boundaries = [(m.start(), m.end()) for m in _NEXT.finditer(raw.lower().replace("ё", "е"))]
    for end, following in [*boundaries, (len(raw), len(raw))]:
        phrase = raw[start:end].strip()
        start = following
        if not 1 <= len(phrase) <= 160:
            return []
        match = _identify(_fold(phrase))
        if not match:
            return []
        kind, slot = match
        if len(slot) > 80 or slot in rows:
            return []  # Conflicting statements have no reliable winner.
        rows[slot] = {"kind": kind, "text": phrase, "slot": slot}
    return list(rows.values())[:2]


def safe_turn(text: str) -> bool:
    """Only known, unambiguous user statements are eligible for automatic memory."""
    return bool(extract(text))
