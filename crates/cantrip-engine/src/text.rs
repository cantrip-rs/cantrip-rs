//! Rules text as it reads now (CR 109.3, 612): the printed text with the words a text-changing effect replaced. The
//! engine reads a card's words through `Query::words`; this is the same change made to the text a player reads. A name is
//! never changed (CR 612.2) - the card's, each of its faces', and every name its text gives a card or a token (`names`) -
//! where the text uses it as the name: a name that is also a type word is that type where the text uses it as one
//! (`used_as_type`: Aurochs's "each other attacking Aurochs"). Nor is what is no rules text: reminder text, and the label
//! leading an ability or a mode - an ability word, a flavor word, a mode's or a chapter's name (`labels`).

use cantrip_api::*;

/// `text`, a text of `card` (its rules text, an ability's, a question its card words), as `words` have it: every color
/// word, basic land type and creature type they change, singular or plural, in the case it was printed in, outside every
/// name `card`'s text has (`names`, read in `cards`), the labels leading its abilities and modes (`labels`) and
/// parenthesized reminder text.
pub fn changed_text(text: &str, card: &CardDef, cards: &CardTable, words: Words) -> String {
    if words.is_printed() {
        return text.to_string();
    }
    let names = names(card, cards);
    changed_outside(text, &names, words)
}

/// The names in `card`'s text that a text-changing effect never changes (CR 612.2, which changes words used as color words,
/// basic land types or creature types, and the 2004-10-04 Sleight of Mind ruling: "You can't Sleight proper nouns"): the
/// name of the card and of each of its faces (a back face, an adventure, an omen, a prepare spell, split halves), each
/// with its short form before a comma ("Hades" for Hades, Sorcerer of Eld), and every name its faces' text gives - a card
/// or token "named [name]", a token made by name ("create Scion of the Deep, a legendary 8/8 ... token"), and a Role
/// token by its Role (CR 111.10j-r: "a Young Hero Role token", "a Sorcerer Role token", where "Sorcerer" is the Role's
/// name and not the creature type). The names of other cards and tokens are those `cards` knows: what a card's text
/// names is a card or a token the game has. Read only where a text change is in effect, never on a printed text.
pub fn names(card: &CardDef, cards: &CardTable) -> Vec<String> {
    let mut faces = vec![card];
    faces.extend(card.back.into_iter().chain(card.adventure).chain(card.omen).chain(card.prepare));
    if let Some((left, right)) = card.split {
        faces.extend([left, right]);
    }
    let mut names: Vec<String> = faces.iter().map(|f| f.name.to_string()).collect();
    for text in faces.iter().map(|f| f.text) {
        // "named [name]" and "create [name], a ... token": the longest name the game has that the text goes on with there;
        // "named [name] or [name]" names each (Dragonstorm Forecaster's "a card named Dragonstorm Globe or Boulderborn Dragon").
        for (at, prefix) in text.match_indices("named ").chain(text.match_indices("create ")).chain(text.match_indices("Create ")) {
            let mut rest = &text[at + prefix.len()..];
            let created = prefix != "named ";
            loop {
                if !rest.starts_with(char::is_uppercase) {
                    break;
                }
                let found = cards
                    .cards
                    .iter()
                    .map(|def| def.name)
                    .filter(|name| !name.is_empty() && rest.starts_with(name))
                    .filter(|name| {
                        let after = &rest[name.len()..];
                        if created { after.starts_with(',') } else { !after.starts_with(char::is_alphanumeric) }
                    })
                    .max_by_key(|name| name.len());
                let Some(found) = found else { break };
                names.push(found.to_string());
                match rest[found.len()..].strip_prefix(" or ").filter(|_| !created) {
                    Some(next) => rest = next,
                    None => break,
                }
            }
        }
        // "a [Role] Role token": the Role's name, with the word Role after it, as the text says it.
        for (at, _) in text.match_indices(" Role token") {
            let before = &text[..at];
            let role = cards.cards.iter().filter(|def| def.subtypes.has(Subtype::Role)).map(|def| def.name).filter(|name| {
                !name.is_empty()
                    && before.ends_with(name)
                    && !before[..before.len() - name.len()].ends_with(char::is_alphanumeric)
            });
            names.extend(role.max_by_key(|name| name.len()).map(|name| format!("{name} Role")));
        }
    }
    let shorts: Vec<String> =
        names.iter().filter_map(|name| name.split_once(", ").map(|(short, _)| short.to_string())).collect();
    names.extend(shorts);
    names.retain(|name| !name.is_empty());
    names.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    names.dedup();
    names
}

/// `text` as `words` have it, outside each of `names` (the longest first), the labels that lead its abilities (`labels`)
/// and parenthesized reminder text.
fn changed_outside(text: &str, names: &[String], words: Words) -> String {
    if words.is_printed() {
        return text.to_string();
    }
    let changed: Vec<Subtype> = Subtype::ALL
        .into_iter()
        .filter(|&s| words.subtype(s) != s)
        .collect();
    let labels = labels(text);
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        // An ability word, a flavor word or a mode's or a chapter's name is no rules text: kept as printed (CR 207.2c-d).
        if let Some(label) = labels.iter().find(|l| l.start == i) {
            out.push_str(&text[label.clone()]);
            i = label.end;
            continue;
        }
        // A name is whole words: what comes before it and after it is no letter. A name that is one word a text change
        // changes (Aurochs, Lizard) is the name only where the text uses it as one (`used_as_type`).
        let starts_word = !text[..i].ends_with(char::is_alphanumeric);
        if depth == 0
            && starts_word
            && let Some(name) = names.iter().find(|name| {
                rest.starts_with(name.as_str())
                    && !rest[name.len()..].starts_with(char::is_alphanumeric)
                    && !(!name.contains(' ') && replaced(name, words, &changed).is_some() && used_as_type(text, i, name.len()))
            })
        {
            out.push_str(name);
            i += name.len();
            continue;
        }
        let c = rest.chars().next().unwrap();
        if !c.is_alphabetic() {
            match c {
                '(' => depth += 1,
                ')' if depth > 0 => depth -= 1,
                _ => {}
            }
            out.push(c);
            i += c.len_utf8();
            continue;
        }
        let len = rest
            .find(|ch: char| !(ch.is_alphanumeric() || ch == '\'' || ch == '-'))
            .unwrap_or(rest.len());
        let word = &rest[..len];
        // A word ends before an apostrophe-s ("Goblin's"), which goes on after it unchanged.
        let (word, len) = match word.find('\'') {
            Some(at) if !word.contains("'t") => (&word[..at], at),
            _ => (word, len),
        };
        match (depth == 0)
            .then(|| replaced(word, words, &changed))
            .flatten()
        {
            Some(new) => {
                agree_article(&mut out, &new);
                out.push_str(&new);
            }
            None => out.push_str(word),
        }
        i += len.max(1);
    }
    out
}

/// The spaced dash between a label and the ability it leads: "Landfall — Whenever ...".
const LABEL_DASH: &str = " \u{2014} ";

/// Where `text` has a label leading an ability or a mode, which is no rules text, so a text-changing effect changes no word
/// in it (CR 612.1, which changes words used as color words, basic land types or creature types): an ability word (CR
/// 207.2c: "Landfall", "Descend 4"), a flavor word (CR 207.2d: "Rat Tail", "Blue Magic"), a mode's name ("• Hire a
/// Mercenary") and a chapter's name ("I, II — Rising Flames"). The content marks none of them, so they are told by their
/// place, as Oracle text writes them: a label is a name ending at the spaced dash after it (" — ") - no sentence (no period,
/// colon or semicolon), on one line and outside any quotation - where an ability or a mode starts: at a paragraph's start,
/// in quotation marks (a granted ability), after an inline bullet or "; or " (a mode, as a card's own ability text runs its
/// modes together), after a Saga's chapter numerals ("I, II — ", themselves a label: the chapter's name), or after a modal
/// instruction (the first mode's name, "choose one — Repair — ..."). An instruction, where an ability starts and ends at such
/// a dash, is rules text: it says "choose" (a modal spell's or ability's, CR 700.2: "Whenever a Swamp you control enters,
/// choose one —", after an ability word too: "Trick Arrows — Whenever ..., choose up to that many — Net — ..."), or it holds a
/// colon (an activated ability's cost and effect, CR 602.1: "{2}: Choose one —"). Whatever follows a label's dash is rules
/// text, a mode's cost too ("• Fire — {0} — ..."). A keyword whose cost is written after a dash has no space around it
/// ("Cycling—Pay 2 life", "Morph—Discard a Zombie card"): that cost is rules text and no label. Where a keyword ability is
/// written before a spaced dash ("Companion — Each creature card in your starting deck is a Cat ..."), the keyword is the
/// label and what follows the dash is rules text.
///
/// Of every card the engine has, each place its text or an ability's has such a dash where an ability or a mode starts, what
/// this decides there is listed in `every_label_that_names_a_changeable_word` where it names a word a text change changes,
/// and wherever it is rules text.
fn labels(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    if !text.contains(LABEL_DASH) {
        return out;
    }
    /// What the segment before the one read was, from where an ability or a mode starts.
    #[derive(PartialEq)]
    enum Before {
        Start,
        Numerals,
        Instruction,
        Label,
    }
    let after = |pattern: &'static str| text.match_indices(pattern).map(|(at, p)| at + p.len());
    let starts = std::iter::once(0)
        .chain(text.match_indices(['\n', '"']).map(|(at, c)| at + c.len()))
        .chain(after(" \u{2022} "))
        .chain(after("; ").map(|at| if text[at..].starts_with("or ") { at + 3 } else { at }));
    for start in starts {
        let (mut at, mut before) = (start, Before::Start);
        while let Some(end) = text[at..].find(LABEL_DASH) {
            let segment = &text[at..at + end];
            if segment.is_empty() || segment.contains(['\n', '"']) {
                break;
            }
            if segment.split(|c: char| !c.is_alphabetic()).any(|w| w.eq_ignore_ascii_case("choose")) {
                // A modal instruction, where an ability starts or after its label: its first mode's name may follow.
                if before == Before::Instruction {
                    break;
                }
                before = Before::Instruction;
            } else if segment.contains(['.', ':', ';']) || before == Before::Label {
                // A sentence, or what follows a label's dash: rules text.
                break;
            } else {
                out.push(at..at + end);
                before = if before == Before::Start && chapter_numerals(segment) { Before::Numerals } else { Before::Label };
            }
            at += end + LABEL_DASH.len();
        }
    }
    out.sort_by_key(|l| l.start);
    out.dedup();
    out
}

/// Whether `label` is a Saga's chapter numerals (CR 714.2b): Roman numerals, or "∞", separated by commas ("I, II, III").
fn chapter_numerals(label: &str) -> bool {
    label.split(", ").all(|n| n == "\u{221e}" || (!n.is_empty() && n.chars().all(|c| matches!(c, 'I' | 'V' | 'X'))))
}

/// The word `word` becomes, if `words` change it: a color word or a subtype, alone, in "non[color]" (Mind Bend's
/// "nonblack creature" to "nongreen creature"), after "non-" ("non-Human creatures") or in a landwalk ability ("forestwalk" to "islandwalk", CR 702.14a).
fn replaced(word: &str, words: Words, changed: &[Subtype]) -> Option<String> {
    // "non-Human creatures": the type after the hyphen.
    for prefix in ["non-", "Non-"] {
        if let Some(rest) = word.strip_prefix(prefix) {
            return replaced(rest, words, changed).map(|new| format!("{prefix}{new}"));
        }
    }
    for prefix in ["non", "Non"] {
        if let Some(rest) = word.strip_prefix(prefix)
            && Color::ALL
                .into_iter()
                .any(|c| c.name().eq_ignore_ascii_case(rest))
        {
            return replaced(rest, words, changed).map(|new| format!("{prefix}{new}"));
        }
    }
    if let Some(land) = word.strip_suffix("walk")
        && let Some(&s) = changed.iter().find(|s| s.name().eq_ignore_ascii_case(land))
    {
        return Some(format!("{}walk", in_case_of(land, words.subtype(s).name())));
    }
    if let Some(color) = Color::ALL
        .into_iter()
        .find(|c| c.name().eq_ignore_ascii_case(word))
    {
        let now = words.color(color);
        return (now != color).then(|| in_case_of(word, now.name()));
    }
    for &s in changed {
        let now = words.subtype(s);
        if word == s.name() {
            return Some(now.name().to_string());
        }
        if word == plural(s.name()) {
            return Some(plural(now.name()));
        }
    }
    None
}

/// The words before a type word that make it one in Oracle text: an article, a determiner or a quantifier, a number, and
/// the modifiers a type takes there ("each other attacking Aurochs", "a green Lizard creature", "two tapped Goblins").
const TYPE_MODIFIERS: [&str; 41] = [
    "a", "an", "another", "other", "each", "every", "all", "any", "no", "that", "those", "these", "the", "this", "attacking",
    "blocking", "tapped", "untapped", "legendary", "nonlegendary", "token", "nontoken", "chosen", "enchanted", "equipped",
    "basic", "snow", "colorless", "multicolored", "monocolored", "one", "two", "three", "four", "five", "six", "seven",
    "eight", "nine", "ten", "x",
];

/// The nouns a type word before them modifies: "a Lizard creature", "an Elf card", "a Goblin token".
const MODIFIED_NOUNS: [&str; 20] = [
    "creature", "creatures", "card", "cards", "token", "tokens", "spell", "spells", "permanent", "permanents", "source", "sources",
    "artifact", "artifacts", "enchantment", "enchantments", "land", "lands", "planeswalker", "planeswalkers",
];

/// Whether the word at `at` of `text`, `len` bytes long - a name of the card's that is a single word a text change can
/// change, its own (Aurochs) or its short form (Lizard for Lizard, Connors's Curse) - is used there as that word, a type
/// or a color word, and not as the name (#3837). CR 612.2 changes a word used as a type, never a name, and the content
/// marks no self-reference, so it is told by its place in the sentence. Oracle text names a card as a proper noun: a noun
/// phrase by itself, with nothing before it that it needs and no noun after it ("Whenever Rhino attacks", "on Jackal",
/// "Nightmare's power", "Lizard Formula", a flavor word). A type word is a common noun or a modifier, and in Oracle text it
/// always has one of these, which is where it is a type:
/// - the word just before it is an article, a determiner, a quantifier, a number or a modifier of a type
///   (`TYPE_MODIFIERS`), a numeral or a power and toughness ("4/4"), a color word, or a type ("Elf Lizard"); "target"
///   too, but not the verb after "that" or "which" ("abilities that target Cloud");
/// - it is written "non-" ("non-Lizard");
/// - it goes on a list of types after "or", "and", "and/or" or a comma ("a Cat, Elemental, or Beast");
/// - the word after it is a noun it modifies (`MODIFIED_NOUNS`) or a type ("Lizard creature", "Lizard Warrior").
///
/// Wherever any card the engine has says one of its own one-word names, it finds a type in two places, the two the engine
/// reads as one: Aurochs's "each other attacking Aurochs" and Lizard, Connors's Curse's "a green Lizard creature"
/// (`a_cards_own_name_is_kept_only_where_its_text_uses_it_as_the_name`).
pub fn used_as_type(text: &str, at: usize, len: usize) -> bool {
    let is_type = |w: &str| Subtype::ALL.iter().any(|s| s.name() == w);
    let is_color = |w: &str| w.eq_ignore_ascii_case("colorless") || Color::ALL.iter().any(|c| c.name().eq_ignore_ascii_case(w));
    let before = &text[..at];
    if before.ends_with("non-") || before.ends_with("Non-") {
        return true;
    }
    // The words just before it, nearest first, each with what comes after it up to the next ("Cat," then "or").
    let mut previous = before.strip_suffix(' ').unwrap_or("").rsplit(' ');
    if let Some(prev) = previous.next().filter(|p| !p.is_empty()) {
        let bare = prev.trim_end_matches(',');
        let lower = bare.to_ascii_lowercase();
        if lower == "target" {
            if !previous.next().is_some_and(|w| w.eq_ignore_ascii_case("that") || w.eq_ignore_ascii_case("which")) {
                return true;
            }
        } else if bare == prev && (TYPE_MODIFIERS.contains(&lower.as_str()) || is_color(bare) || is_type(bare) || number(bare)) {
            return true;
        }
        // A list of types: the item before the conjunction or the comma is one.
        let item = if bare != prev { Some(bare) } else if ["or", "and", "and/or"].contains(&prev) { previous.next().map(|w| w.trim_end_matches(',')) } else { None };
        if item.is_some_and(is_type) {
            return true;
        }
    }
    let after = &text[at + len..];
    let next = after.strip_prefix(' ').map(|a| a.split(|c: char| !c.is_alphanumeric()).next().unwrap_or(""));
    next.is_some_and(|n| MODIFIED_NOUNS.contains(&n) || is_type(n))
}

/// Whether `word` is a numeral ("2") or a power and toughness ("4/4", "X/X", "*/*").
fn number(word: &str) -> bool {
    let part = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit() || matches!(c, 'X' | '*' | '+' | '-'));
    (!word.is_empty() && word.chars().all(|c| c.is_ascii_digit())) || word.split_once('/').is_some_and(|(p, t)| part(p) && part(t))
}

/// The article "a" or "an" written just before a word that was replaced, made to agree with the word it is now: "an Elf"
/// reads "a Goblin", and "a Mountain" reads "an Island".
fn agree_article(out: &mut String, new: &str) {
    let Some(before) = out.strip_suffix(' ') else { return };
    let start = before.char_indices().rev().take_while(|&(_, c)| c.is_alphabetic()).last().map_or(before.len(), |(at, _)| at);
    let vowel = new.starts_with(['A', 'E', 'I', 'O', 'a', 'e', 'i', 'o'])
        || (new.starts_with(['U', 'u']) && !new.get(1..3).is_some_and(|s| s.eq_ignore_ascii_case("ni")));
    let article = match (&before[start..], vowel) {
        ("a", true) => "an",
        ("an", false) => "a",
        ("A", true) => "An",
        ("An", false) => "A",
        _ => return,
    };
    let end = before.len();
    out.replace_range(start..end, article);
}

/// `new` written as `old` was: lower case for a color word mid-sentence, capitalized at its start.
fn in_case_of(old: &str, new: &str) -> String {
    if old.chars().next().is_some_and(char::is_lowercase) {
        new.to_lowercase()
    } else {
        new.to_string()
    }
}

/// How a subtype is written in the plural: "Goblins", "Elves", "Plains".
pub fn plural(name: &str) -> String {
    match name {
        "Elf" => "Elves".into(),
        "Dwarf" => "Dwarves".into(),
        "Wolf" => "Wolves".into(),
        "Werewolf" => "Werewolves".into(),
        "Fungus" => "Fungi".into(),
        "Ox" => "Oxen".into(),
        "Mouse" => "Mice".into(),
        "Cyclops" => "Cyclopes".into(),
        "Plains" | "Sheep" | "Fish" | "Merfolk" | "Kithkin" | "Moonfolk" | "Samurai" | "Kor"
        | "Aetherborn" => name.into(),
        _ if name.ends_with('s')
            || name.ends_with('x')
            || name.ends_with("ch")
            || name.ends_with("sh") =>
        {
            format!("{name}es")
        }
        _ if name.ends_with('y')
            && !name.ends_with("ey")
            && !name.ends_with("ay")
            && !name.ends_with("oy") =>
        {
            format!("{}ies", &name[..name.len() - 1])
        }
        _ => format!("{name}s"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(from: Word, to: Word) -> Words {
        Words::NONE.changed(from, to)
    }

    /// The text outside the one card name `name` (and its short form), as for a card whose text names no other.
    fn changed_text(text: &str, name: &str, words: Words) -> String {
        let mut names = vec![name.to_string()];
        names.extend(name.split_once(", ").map(|(short, _)| short.to_string()));
        names.retain(|n| !n.is_empty());
        changed_outside(text, &names, words)
    }

    static SCION: CardDef = CardDef { name: "Scion of the Deep", types: TypeSet::of(&[CardType::Creature]), subtypes: SubtypeSet::of(&[Subtype::Octopus]), ..CardDef::BLANK };
    static SORCERER_ROLE: CardDef = CardDef { name: "Sorcerer", types: TypeSet::of(&[CardType::Enchantment]), subtypes: SubtypeSet::of(&[Subtype::Aura, Subtype::Role]), ..CardDef::BLANK };
    static YOUNG_HERO_ROLE: CardDef = CardDef { name: "Young Hero", types: TypeSet::of(&[CardType::Enchantment]), subtypes: SubtypeSet::of(&[Subtype::Aura, Subtype::Role]), ..CardDef::BLANK };
    static GOBLIN_TOKEN: CardDef = CardDef { name: "Goblin", types: TypeSet::of(&[CardType::Creature]), subtypes: SubtypeSet::of(&[Subtype::Goblin]), ..CardDef::BLANK };
    static KIORA: CardDef = CardDef {
        name: "Kiora, the Rising Tide",
        text: "Whenever Kiora attacks, you may create Scion of the Deep, a legendary 8/8 blue Octopus creature token. Scions get +1/+1.",
        ..CardDef::BLANK
    };
    static VENDOR: CardDef = CardDef {
        name: "Role Vendor",
        text: "Create a Sorcerer Role token attached to target Sorcerer. Create a Young Hero Role token. Create a Goblin token.",
        ..CardDef::BLANK
    };
    static HADES: CardDef = CardDef { name: "Hades, Sorcerer of Eld", text: "Sorcerers you control have vigilance.", ..CardDef::BLANK };
    static EMET: CardDef = CardDef { name: "Emet-Selch, Unsundered", text: "You may transform Emet-Selch.", back: Some(&HADES), ..CardDef::BLANK };
    static SEEKER: CardDef = CardDef { name: "Scion Seeker", text: "Search your library for a card named Scion of the Deep or a Scion card.", ..CardDef::BLANK };
    static FORECASTER: CardDef = CardDef { name: "Scion Forecaster", text: "Search your library for a card named Scion of the Deep or Goblin, then a Scion.", ..CardDef::BLANK };

    fn table() -> &'static CardTable {
        Box::leak(Box::new(CardTable::new([&SCION, &SORCERER_ROLE, &YOUNG_HERO_ROLE, &GOBLIN_TOKEN, &KIORA, &VENDOR, &HADES, &EMET, &SEEKER, &FORECASTER])))
    }

    /// #3827: a name is never changed (CR 612.2) - a token the text creates by name, a Role's name, a face's name, a card
    /// "named" - while the same word used as a creature type is, in the card's own text and in a caption of the card.
    #[test]
    fn the_names_a_cards_text_gives_are_never_changed() {
        let cards = table();
        let scion = change(Word::Subtype(Subtype::Scion), Word::Subtype(Subtype::Goblin));
        assert_eq!(
            super::changed_text(KIORA.text, &KIORA, cards, scion),
            "Whenever Kiora attacks, you may create Scion of the Deep, a legendary 8/8 blue Octopus creature token. Goblins get +1/+1."
        );
        assert_eq!(super::changed_text("create Scion of the Deep?", &KIORA, cards, scion), "create Scion of the Deep?");
        assert_eq!(
            super::changed_text(SEEKER.text, &SEEKER, cards, scion),
            "Search your library for a card named Scion of the Deep or a Goblin card."
        );

        let sorcerer = change(Word::Subtype(Subtype::Sorcerer), Word::Subtype(Subtype::Elf));
        assert_eq!(
            super::changed_text(VENDOR.text, &VENDOR, cards, sorcerer),
            "Create a Sorcerer Role token attached to target Elf. Create a Young Hero Role token. Create a Goblin token."
        );
        assert_eq!(super::changed_text("pay {cost} to create a Sorcerer Role token?", &VENDOR, cards, sorcerer), "pay {cost} to create a Sorcerer Role token?");
        let hero = change(Word::Subtype(Subtype::Hero), Word::Subtype(Subtype::Goblin));
        assert_eq!(super::changed_text("create a Young Hero Role token?", &VENDOR, cards, hero), "create a Young Hero Role token?");
        // A token named for its creature type is no name the text gives: "a Goblin token" is the creature type.
        let goblin = change(Word::Subtype(Subtype::Goblin), Word::Subtype(Subtype::Elf));
        assert_eq!(super::changed_text("Create a Goblin token.", &VENDOR, cards, goblin), "Create an Elf token.");
        // "Named [name] or [name]" names each (Dragonstorm Forecaster's "Dragonstorm Globe or Boulderborn Dragon").
        assert_eq!(
            super::changed_text(FORECASTER.text, &FORECASTER, cards, goblin.changed(Word::Subtype(Subtype::Scion), Word::Subtype(Subtype::Elf))),
            "Search your library for a card named Scion of the Deep or Goblin, then an Elf."
        );

        // The back face's name, from the front face's caption; the back face's own text still changes.
        assert_eq!(super::changed_text("It becomes Hades, Sorcerer of Eld", &EMET, cards, sorcerer), "It becomes Hades, Sorcerer of Eld");
        assert_eq!(super::changed_text(HADES.text, &HADES, cards, sorcerer), "Elves you control have vigilance.");
        assert!(names(&EMET, cards).iter().any(|n| n == "Hades"), "a face's short name");
    }

    #[test]
    fn a_land_type_in_a_landwalk_and_a_color_after_non_are_replaced() {
        let w = change(
            Word::Subtype(Subtype::Island),
            Word::Subtype(Subtype::Swamp),
        );
        assert_eq!(
            changed_text("Other Merfolk have islandwalk.\nIslandwalk", "Lord", w),
            "Other Merfolk have swampwalk.\nSwampwalk"
        );
        assert_eq!(
            changed_text("Snow islandwalk (a snow Island)", "Walker", w),
            "Snow swampwalk (a snow Island)"
        );
        let w = change(Word::Color(Color::Black), Word::Color(Color::Green));
        assert_eq!(
            changed_text("Destroy target nonblack creature.", "Doom Blade", w),
            "Destroy target nongreen creature."
        );
    }

    #[test]
    fn a_color_word_is_replaced_in_its_case_and_a_mana_symbol_is_not() {
        let w = change(Word::Color(Color::Blue), Word::Color(Color::Red));
        assert_eq!(
            changed_text(
                "Counter target spell if it's blue. Blue creatures get {U}.",
                "Pyroblast",
                w
            ),
            "Counter target spell if it's red. Red creatures get {U}."
        );
    }

    #[test]
    fn a_creature_type_is_replaced_singular_and_plural_and_the_name_and_reminder_text_are_not() {
        let w = change(Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin));
        assert_eq!(
            changed_text(
                "Other Elves you control get +1/+1. Elf Lord's Elf (an Elf).",
                "Elf Lord",
                w
            ),
            "Other Goblins you control get +1/+1. Elf Lord's Goblin (an Elf)."
        );
    }

    #[test]
    fn a_land_type_is_replaced_in_a_fetch_lands_text() {
        let w = change(
            Word::Subtype(Subtype::Mountain),
            Word::Subtype(Subtype::Island),
        );
        assert_eq!(
            changed_text(
                "Search your library for a Mountain or Plains card. Sacrifice Arid Mesa.",
                "Arid Mesa",
                w
            ),
            "Search your library for an Island or Plains card. Sacrifice Arid Mesa."
        );
    }

    #[test]
    fn an_article_agrees_with_the_word_that_replaced_the_one_after_it() {
        let goblin = change(Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin));
        assert_eq!(
            changed_text("Create an Elf Warrior. An Elf attacks; a lone Elf.", "Huntmaster", goblin),
            "Create a Goblin Warrior. A Goblin attacks; a lone Goblin."
        );
        let elf = change(Word::Subtype(Subtype::Goblin), Word::Subtype(Subtype::Elf));
        assert_eq!(changed_text("Create a Goblin. A Goblin.", "Krenko", elf), "Create an Elf. An Elf.");
        let unicorn = change(Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Unicorn));
        assert_eq!(changed_text("Create an Elf.", "Huntmaster", unicorn), "Create a Unicorn.");
        // A word ending in "a" is no article: "Banana" is left as it is.
        assert_eq!(changed_text("Banana Elf", "Huntmaster", goblin), "Banana Goblin");
    }

    #[test]
    fn nameless_text_still_advances_and_changes_words() {
        let words = change(Word::Subtype(Subtype::Wall), Word::Subtype(Subtype::Elf));
        assert_eq!(
            changed_text("1/6 Wall artifact creature", "", words),
            "1/6 Elf artifact creature"
        );
    }

    /// #3837: a one-word name a text change changes is the name only where the text uses it as one (`used_as_type`): after a
    /// determiner, a number, a power and toughness or "target" (not the verb), "non-", in a list of types, before a noun,
    /// and in the plural it is the type.
    #[test]
    fn a_name_is_a_type_where_the_text_uses_it_as_one() {
        let goblin = change(Word::Subtype(Subtype::Beast), Word::Subtype(Subtype::Goblin));
        assert_eq!(
            changed_text(
                "Whenever Beast attacks, each other Beast and each non-Beast creature, a Cat or Beast, a Cat, Beast, or Elf, two \
                 Beast tokens, other Beasts, a 2/2 Beast, target Beast, a Beast Warrior, abilities that target Beast. Beast's power.",
                "Beast, Erudite Aerialist",
                goblin
            ),
            "Whenever Beast attacks, each other Goblin and each non-Goblin creature, a Cat or Goblin, a Cat, Goblin, or Elf, two \
             Goblin tokens, other Goblins, a 2/2 Goblin, target Goblin, a Goblin Warrior, abilities that target Beast. Beast's power."
        );
    }

    /// #3845: the label leading an ability - an ability word, a flavor word, a mode's or a chapter's name - is no rules text
    /// and keeps its words; what follows its dash, a keyword's cost after an unspaced dash and a modal ability's or an
    /// activated ability's instruction before a dash are rules text and change.
    #[test]
    fn a_label_leading_an_ability_keeps_its_words_and_rules_text_changes() {
        let rat = change(Word::Subtype(Subtype::Rat), Word::Subtype(Subtype::Goblin));
        assert_eq!(
            changed_text("Rat Tail \u{2014} When this Rat dies, create a Treasure token.", "Undercity Dire Rat", rat),
            "Rat Tail \u{2014} When this Goblin dies, create a Treasure token."
        );
        let blue = change(Word::Color(Color::Blue), Word::Color(Color::Red));
        assert_eq!(
            changed_text("Blue Magic \u{2014} Counter target blue spell.\nWard\u{2014}Discard a blue card.", "Quistis Trepe", blue),
            "Blue Magic \u{2014} Counter target red spell.\nWard\u{2014}Discard a red card."
        );
        // A mode's name after its bullet; a mode's own text, as a card writes it, starting with its name.
        let mercenary = change(Word::Subtype(Subtype::Mercenary), Word::Subtype(Subtype::Elf));
        assert_eq!(
            changed_text("Choose one \u{2014}\n\u{2022} Hire a Mercenary \u{2014} Create a 3/2 Mercenary token.", "Connections", mercenary),
            "Choose one \u{2014}\n\u{2022} Hire a Mercenary \u{2014} Create a 3/2 Elf token."
        );
        assert_eq!(changed_text("Hire a Mercenary \u{2014} Create a Mercenary.", "Connections", mercenary), "Hire a Mercenary \u{2014} Create an Elf.");
        // A chapter's numerals and its name; a chapter without one.
        let dragon = change(Word::Subtype(Subtype::Dragon), Word::Subtype(Subtype::Elf));
        assert_eq!(
            changed_text("I, II \u{2014} Dragon Flames \u{2014} Each Dragon gets +1/+0.\nIII \u{2014} Create a Dragon.", "Saga", dragon),
            "I, II \u{2014} Dragon Flames \u{2014} Each Elf gets +1/+0.\nIII \u{2014} Create an Elf."
        );
        // A modal ability's and an activated ability's instruction is rules text; so is the text around a quoted ability,
        // whose own label keeps its words.
        let swamp = change(Word::Subtype(Subtype::Swamp), Word::Subtype(Subtype::Island));
        assert_eq!(
            changed_text("Whenever a Swamp you control enters, choose one \u{2014}\n{2}, Sacrifice a Swamp: Choose one \u{2014}", "Presence", swamp),
            "Whenever an Island you control enters, choose one \u{2014}\n{2}, Sacrifice an Island: Choose one \u{2014}"
        );
        let cat = change(Word::Subtype(Subtype::Cat), Word::Subtype(Subtype::Elf));
        assert_eq!(
            changed_text("Create a green Cat token with \"Cat Nap \u{2014} Whenever a Cat attacks, draw.\"", "Ka-Zar", cat),
            "Create a green Elf token with \"Cat Nap \u{2014} Whenever an Elf attacks, draw.\""
        );
        // A keyword before a spaced dash: the keyword is the label, what follows it rules text.
        assert_eq!(
            changed_text("Companion \u{2014} Each creature card in your starting deck is a Cat.", "Kaheera", cat),
            "Companion \u{2014} Each creature card in your starting deck is an Elf."
        );
        assert!(labels("Flying\nWhenever a Cat attacks, draw a card.").is_empty());
        // A card's own ability text running its modes together: an ability word, its modal instruction, then each mode's name
        // after the instruction, a semicolon (and "or") or a bullet; a mode's cost after its name is rules text.
        let goblin = change(Word::Subtype(Subtype::Goblin), Word::Subtype(Subtype::Elf));
        assert_eq!(
            changed_text(
                "Goblin Tricks \u{2014} Whenever a Goblin attacks, choose one \u{2014} Goblin Net \u{2014} Tap target Goblin; Goblin Bomb \
                 \u{2014} It deals 2 damage to a Goblin; or Goblin Gift \u{2014} Draw. \u{2022} Goblin Ball \u{2014} Untap a Goblin.",
                "Hawkeye",
                goblin
            ),
            "Goblin Tricks \u{2014} Whenever an Elf attacks, choose one \u{2014} Goblin Net \u{2014} Tap target Elf; Goblin Bomb \
             \u{2014} It deals 2 damage to an Elf; or Goblin Gift \u{2014} Draw. \u{2022} Goblin Ball \u{2014} Untap an Elf."
        );
        assert_eq!(
            changed_text("\u{2022} Goblin Fire \u{2014} {0} \u{2014} It deals 1 damage to each Goblin.", "Fire Magic", goblin),
            "\u{2022} Goblin Fire \u{2014} {0} \u{2014} It deals 1 damage to each Elf."
        );
    }

    /// Whether `text` names a word a text change can change, in any case, singular or plural, after "non" or in a landwalk.
    fn names_a_changeable_word(text: &str) -> bool {
        let one = |w: &str| {
            changeable(w)
                || Color::ALL.iter().any(|c| c.name().eq_ignore_ascii_case(w))
                || Subtype::ALL.iter().any(|s| changeable(s.name()) && plural(s.name()) == w)
                || w.to_lowercase().strip_suffix("walk").is_some_and(|land| Subtype::ALL.iter().any(|s| changeable(s.name()) && s.name().eq_ignore_ascii_case(land)))
        };
        text.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '\''))
            .map(|w| w.split('\'').next().unwrap_or(""))
            .map(|w| w.trim_start_matches("non-").trim_start_matches("Non-"))
            .any(|w| !w.is_empty() && (one(w) || w.strip_prefix("non").is_some_and(|c| Color::ALL.iter().any(|x| x.name().eq_ignore_ascii_case(c)))))
    }

    /// What `labels` decides at every spaced dash of every card's text and its abilities' (each of its faces'): the label
    /// ending at it, or else the rules text before it from the start of its line, its quotation or the dash before it. Listed,
    /// the card, that text and the decision, where the text names a word a text change changes, and where it is rules text
    /// other than a modal instruction (which says "choose"); with how many dashes there are, how many end a label and how many
    /// an instruction.
    fn dashed_starts() -> (Vec<String>, usize, usize, usize) {
        let (mut out, mut labelled, mut all, mut instructions) = (Vec::new(), 0, 0, 0);
        for def in &crate::cards().cards {
            let mut faces = vec![*def];
            faces.extend(def.back.into_iter().chain(def.adventure).chain(def.omen).chain(def.prepare));
            if let Some((left, right)) = def.split {
                faces.extend([left, right]);
            }
            for (face, text) in faces.iter().flat_map(|f| std::iter::once((f, f.text)).chain(f.abilities.iter().map(move |a| (f, a.text())))) {
                let found = labels(text);
                for (dash, _) in text.match_indices(LABEL_DASH) {
                    let before = &text[..dash];
                    let from = before.rfind(['\n', '"']).map_or(0, |at| at + 1).max(before.rfind(LABEL_DASH).map_or(0, |at| at + LABEL_DASH.len()));
                    all += 1;
                    let (segment, decided) = match found.iter().find(|l| l.end == dash) {
                        Some(l) => (&text[l.clone()], "label"),
                        None => (&text[from..dash], "rules text"),
                    };
                    labelled += usize::from(decided == "label");
                    let instruction = segment.split(|c: char| !c.is_alphabetic()).any(|w| w.eq_ignore_ascii_case("choose"));
                    instructions += usize::from(instruction && decided == "rules text");
                    if names_a_changeable_word(segment) || (decided == "rules text" && !instruction) {
                        out.push(format!("{} | {segment} | {decided}", face.name));
                    }
                }
            }
        }
        out.sort();
        out.dedup();
        (out, labelled, all, instructions)
    }

    /// #3845: of every card the engine has, wherever its text or an ability's has a spaced dash, what `labels` decides there
    /// (`dashed_starts`): the ability words, flavor words and modes' names that name a word a text change changes are labels
    /// and keep their words; a mode's cost after its name is rules text, and so is every modal instruction (counted).
    #[test]
    fn every_label_that_names_a_changeable_word() {
        const DECIDED: &[&str] = &[
            "Black Market Connections | \u{2022} Hire a Mercenary | label",
            "Breeches, Eager Pillager | Whenever a Pirate you control attacks, choose one that hasn't been chosen this turn | rules text",
            "Dathon and Picard at El-Adrel | \u{2022} Shaka, When the Walls Fell | label",
            "Dread Presence | Whenever a Swamp you control enters, choose one | rules text",
            "Fire Magic | {0} | rules text",
            "Fire Magic | {2} | rules text",
            "Fire Magic | {5} | rules text",
            "Flash Thompson, Spider-Fan | \u{2022} Hero Worship | label",
            "G'raha Tia | The Allagan Eye | label",
            "Green Goblin | Goblin Formula | label",
            "Ice Magic | {0} | rules text",
            "Ice Magic | {2} | rules text",
            "Ice Magic | {5}{U} | rules text",
            "Kastral, the Windcrested | Whenever one or more Birds you control deal combat damage to a player, choose one | rules text",
            "Lizard, Connors's Curse | Lizard Formula | label",
            "Paladin's Arms | Lightbringer and Hero's Shield | label",
            "Quistis Trepe | Blue Magic | label",
            "Restoration Magic | {0} | rules text",
            "Restoration Magic | {1} | rules text",
            "Restoration Magic | {3}{W} | rules text",
            "Stegron the Dinosaur Man | Dinosaur Formula | label",
            "Test of Identity | \u{2022} I Am Klingon | label",
            "The Unbeatable Squirrel Girl | Do You Like Squirrels? | label",
            "The Unbeatable Squirrel Girl | I LOVE Squirrels! | label",
            "Thunder Magic | {0} | rules text",
            "Thunder Magic | {3} | rules text",
            "Thunder Magic | {5}{R} | rules text",
            "Tifa's Limit Break | {0} | rules text",
            "Tifa's Limit Break | {2} | rules text",
            "Tifa's Limit Break | {6}{G} | rules text",
            "Undercity Dire Rat | Rat Tail | label",
            "Venat, Heart of Hydaelyn | Hero's Sundering | label",
            "Vincent's Limit Break | {0} | rules text",
            "Vincent's Limit Break | {1} | rules text",
            "Vincent's Limit Break | {3} | rules text",
            "Vincent's Limit Break | \u{2022} Galian Beast | label",
            "White Widow, Free Agent | When White Widow enters, choose one | rules text",
        ];
        let (found, labelled, all, instructions) = dashed_starts();
        assert_eq!(found, DECIDED, "\n{}\n", found.iter().map(|l| format!("            {l:?},")).collect::<Vec<_>>().join("\n"));
        assert!(all > 1000 && labelled > 700 && instructions > 50, "{labelled} labels and {instructions} instructions of {all}");

        // As the Oracle text view shows them.
        let cards = crate::cards();
        let shown = |name: &str, from: Word, to: Word| {
            let def = cards.cards.iter().find(|d| d.name == name).expect(name);
            super::changed_text(def.text, def, cards, change(from, to))
        };
        let rat = shown("Undercity Dire Rat", Word::Subtype(Subtype::Rat), Word::Subtype(Subtype::Goblin));
        assert!(rat.starts_with("Rat Tail \u{2014} When this creature dies"), "{rat}");
        let quistis = shown("Quistis Trepe", Word::Color(Color::Blue), Word::Color(Color::Red));
        assert!(quistis.contains("Blue Magic \u{2014}"), "{quistis}");
        let mercenary = shown("Black Market Connections", Word::Subtype(Subtype::Mercenary), Word::Subtype(Subtype::Elf));
        assert!(mercenary.contains("\u{2022} Hire a Mercenary \u{2014} Create a 3/2 colorless Shapeshifter"), "{mercenary}");
        let swamp = shown("Dread Presence", Word::Subtype(Subtype::Swamp), Word::Subtype(Subtype::Island));
        assert!(swamp.starts_with("Whenever an Island you control enters, choose one"), "{swamp}");
    }

    /// Whether `word` is one a text change can change: a color word, a creature type or a basic land type (CR 612.1).
    fn changeable(word: &str) -> bool {
        Color::ALL.iter().any(|c| c.name().eq_ignore_ascii_case(word))
            || Subtype::ALL.iter().any(|s| s.name() == word && (s.is_creature_type() || [Subtype::Plains, Subtype::Island, Subtype::Swamp, Subtype::Mountain, Subtype::Forest].contains(s)))
    }

    /// Every place a card's text says one of its own one-word names (its name, or its short form before a comma; on any of
    /// its faces): the card, the word, the text around it with the word in brackets, and what `used_as_type` decides. Of the
    /// names a text change can change (`changeable`) when `changeable_only`, else of every one-word name.
    fn own_names(changeable_only: bool) -> Vec<String> {
        let mut seen: Vec<(&str, &str)> = Vec::new();
        let mut out = Vec::new();
        for def in &crate::cards().cards {
            let mut faces = vec![*def];
            faces.extend(def.back.into_iter().chain(def.adventure).chain(def.omen).chain(def.prepare));
            if let Some((left, right)) = def.split {
                faces.extend([left, right]);
            }
            let names = names(def, crate::cards());
            for face in &faces {
                let short = face.name.split_once(", ").map(|(short, _)| short);
                for word in [Some(face.name), short].into_iter().flatten() {
                    if word.is_empty() || word.contains(' ') || (changeable_only && !changeable(word)) {
                        continue;
                    }
                    let mut said = out.iter().any(|line: &String| line.starts_with(&format!("{} | {word} | ", face.name)));
                    for text in faces.iter().map(|f| f.text) {
                        if seen.contains(&(word, text)) {
                            continue;
                        }
                        seen.push((word, text));
                        for (at, _) in text.match_indices(word) {
                            let whole = !text[..at].ends_with(char::is_alphanumeric) && !text[at + word.len()..].starts_with(char::is_alphanumeric);
                            // Within a longer name the text has (a face's: Aang's "transform Avatar Aang"), it is that name.
                            let within = names.iter().filter(|n| n.len() > word.len()).any(|n| {
                                n.match_indices(word).any(|(k, _)| k <= at && text[at - k..].starts_with(n.as_str()))
                            });
                            if !whole || within {
                                continue;
                            }
                            let from = text[..at].char_indices().rev().take(28).last().map_or(at, |(i, _)| i);
                            let to = text[at + word.len()..].char_indices().nth(24).map_or(text.len(), |(i, _)| at + word.len() + i);
                            let decided = if used_as_type(text, at, word.len()) { "type" } else { "name" };
                            out.push(format!("{} | {word} | {}[{word}]{} | {decided}", face.name, &text[from..at], &text[at + word.len()..to]).replace('\n', " / "));
                            said = true;
                        }
                    }
                    if changeable_only && !said {
                        out.push(format!("{} | {word} | not in its text | -", face.name));
                    }
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// #3837: a card's own name, or its short form, that is also a word a text change changes is kept only where the text
    /// uses it as the name (CR 612.2), and changed where it uses it as the type, as the engine reads it (`g.words`):
    /// Aurochs's "each other attacking Aurochs" and Lizard, Connors's Curse's "a green Lizard creature" are the two places.
    /// Every card the engine has whose one-word name or short name is such a word, each place its text says it, and what
    /// `used_as_type` decides there.
    #[test]
    fn a_cards_own_name_is_kept_only_where_its_text_uses_it_as_the_name() {
        const DECIDED: &[&str] = &[
            "Atog | Atog | not in its text | -",
            "Aurochs | Aurochs | rn for each other attacking [Aurochs]. | type",
            "Bard, King of Dale | Bard | not in its text | -",
            "Beast, Erudite Aerialist | Beast | e or more +1/+1 counters on [Beast] this turn, he has flyin | name",
            "Beast, Erudite Aerialist | Beast | rn, he has flying. / Whenever [Beast] deals combat damage to  | name",
            "Camel | Camel | not in its text | -",
            "Cockatrice | Cockatrice | not in its text | -",
            "Forest | Forest | not in its text | -",
            "Homarid | Homarid | not in its text | -",
            "Island | Island | not in its text | -",
            "Jackal, Genius Geneticist | Jackal | Then put a +1/+1 counter on [Jackal]. (The copy becomes a to | name",
            "Jackal, Genius Geneticist | Jackal | ll with mana value equal to [Jackal]'s power, copy that spel | name",
            "Juggernaut | Juggernaut | not in its text | -",
            "Kor, Cause of Vengeance | Kor | not in its text | -",
            "Leviathan | Leviathan | not in its text | -",
            "Lhurgoyf | Lhurgoyf | [Lhurgoyf]'s power is equal to the | name",
            "Lizard, Connors's Curse | Lizard | Trample / [Lizard] Formula \u{2014} When Lizard,  | name",
            "Lizard, Connors's Curse | Lizard | ilities and becomes a green [Lizard] creature with base powe | type",
            "Mountain | Mountain | not in its text | -",
            "Nightmare | Nightmare | ures with flying or reach.) / [Nightmare]'s power and toughness a | name",
            "Orgg | Orgg | not in its text | -",
            "Orion | Orion | not in its text | -",
            "Phoenix, Warden of Fire | Phoenix | d to the battlefield. Exile [Phoenix], then return it to the  | name",
            "Phoenix, Warden of Fire | Phoenix | r.) / I, II \u{2014} Rising Flames \u{2014} [Phoenix] deals 2 damage to each  | name",
            "Plains | Plains | not in its text | -",
            "Q, Stacking the Deck | Q | When [Q] enters, shuffle your li | name",
            "Q, Your Illustrious Host | Q | not in its text | -",
            "Rhino, Barreling Brute | Rhino | ce, trample, haste / Whenever [Rhino] attacks, if you've cast | name",
            "Scarecrow | Scarecrow | not in its text | -",
            "Scorpion, Seething Striker | Scorpion | not in its text | -",
            "Shapeshifter | Shapeshifter | e a number between 0 and 7. / [Shapeshifter]'s power is equal to the | name",
            "Sorcerer | Sorcerer | not in its text | -",
            "Splinter, Hamato Yoshi | Splinter | not in its text | -",
            "Splinter, Radical Rat | Splinter | not in its text | -",
            "Swamp | Swamp | not in its text | -",
            "Vulcan | Vulcan | not in its text | -",
            "Wolverine, Fierce Fighter | Wolverine | Haste / When [Wolverine] enters, he fights up to | name",
            "Wolverine, Fierce Fighter | Wolverine | If damage would be dealt to [Wolverine], instead that damage is | name",
            "Wraith, Vicious Vigilante | Wraith | Double strike / Fear Gas \u{2014} [Wraith] can't be blocked. | name",
        ];
        let found = own_names(true);
        assert_eq!(found, DECIDED, "\n{}\n", found.join("\n"));
        // Of every card's own one-word names, wherever its text says them, only those two are types.
        let every = own_names(false);
        let types: Vec<&String> = every.iter().filter(|line| line.ends_with("| type")).collect();
        assert_eq!(types.len(), 2, "{types:#?}");
        assert!(every.len() > 700, "{}", every.len());

        let cards = crate::cards();
        let to_goblin = |from: Subtype| change(Word::Subtype(from), Word::Subtype(Subtype::Goblin));
        let shown = |name: &str, from: Subtype| {
            let def = cards.cards.iter().find(|d| d.name == name).expect(name);
            super::changed_text(def.text, def, cards, to_goblin(from))
        };
        assert!(shown("Aurochs", Subtype::Aurochs).ends_with("for each other attacking Goblin."));
        let lizard = shown("Lizard, Connors's Curse", Subtype::Lizard);
        assert!(lizard.contains("Lizard Formula \u{2014} When Lizard, Connors's Curse enters"), "{lizard}");
        assert!(lizard.contains("becomes a green Goblin creature with base power and toughness 4/4"), "{lizard}");
        assert!(shown("Rhino, Barreling Brute", Subtype::Rhino).contains("Whenever Rhino attacks"));
        assert!(shown("Nightmare", Subtype::Nightmare).contains("Nightmare's power"));
    }
}
