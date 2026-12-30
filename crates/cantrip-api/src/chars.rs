//! Computed characteristics (CR 613): what an object is once every continuous effect has been applied.

use cantrip_state::*;
use crate::{CardDef, CardTable, LayerQuery};

/// A quality an object or a player has protection from (CR 702.16a): instances from one quality are redundant (CR 702.16m),
/// from two qualities two abilities (CR 702.16h). `Type` and `SpellType` ("from instant spells") are a `CardType`'s number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProtectionQuality {
    Everything,
    Player(PlayerId),
    Color(Color),
    Colorless,
    Monocolored,
    Multicolored,
    Name,
    Type(u8),
    Subtype(Subtype),
    CreaturesWithout(Subtype),
    CreaturesOf(Subtype),
    ManaValue,
    ColoredSpells,
    SpellType(u8),
    Snow,
    Corrupted,
    RingBearers,
    Spells,
    /// Permanents that were cast this turn: of the history, so the rules find it (`ops::protections_prevent`), not `protections_from`.
    CastThisTurn,
}

/// One object's characteristics as the layer system computed them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chars {
    /// The card whose name and printed values it has: its own, or the one it copies.
    pub card: CardId,
    /// The card whose rules text it has: `card`, but where an exchange of text boxes gave it another object's (CR 612.5,
    /// `Obj::text`). What is asked of its text - its abilities and whatever else its card lists - is asked of this one.
    pub text: CardId,
    /// Its name: the card's, or the one a copy effect says it has (CR 707.9b).
    pub name: &'static str,
    pub types: TypeSet,
    pub supertypes: Supertypes,
    pub subtypes: SubtypeSet,
    pub colors: ColorSet,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    /// Its base power: its power as layers 7a and 7b leave it (CR 613.4a, 613.4b; the rulings of the cards that ask), before
    /// what modifies it (7c, counters among them) and what switches it (7d). The layers note it as 7c begins, so it is
    /// settled in the finished characteristics and in a read from 7c on; a static ability's read in an earlier layer finds
    /// the copiable value. `None` where `power` is none for having no power at all (CR 208.3).
    pub base_power: Option<i32>,
    /// Its base toughness, noted with `base_power` and settled where that is.
    pub base_toughness: Option<i32>,
    pub keywords: Keywords,
    /// Protection from these colors (CR 702.16a), from instances that remove every Aura with the color (CR 702.16c). The
    /// colors of the instances that spare some Auras are `protection_spared`'s; `protection_colors` is every color.
    pub protection: ColorSet,
    /// Protection whose instances don't remove some Auras (CR 702.16n): Black Ward's "This effect doesn't remove this Aura",
    /// Spectra Ward's "doesn't remove Auras". Protection in every other respect (`protected_from`); only the Aura state-based
    /// action, and for `Spares::Already` the Equipment one, reads what it spares (`protection_removes`).
    pub protection_spared: SparedProtection,
    /// Protection from objects of these numbers of colors (CR 702.16a, 105.2a-c): "protection from colorless", "from
    /// monocolored", "from multicolored", each a quality of its own (`protections_from`).
    pub protection_color_counts: ColorCounts,
    /// Protection from players (CR 702.16a): a bit per seat, every seat a game deals (`MAX_SEATS`).
    pub protection_players: u8,
    /// Protection from objects of these card types (CR 702.16a): "protection from creatures", "protection from instants".
    pub protection_types: TypeSet,
    /// Protection from objects with any of these subtypes (CR 702.16a): "protection from Demons and from Dragons", a source
    /// that is a creature of one of those types.
    pub protection_subtypes: SubtypeSet,
    /// Protection from creatures that lack a subtype (CR 702.16a), one instance for each subtype here: "protection from non-Spirit
    /// creatures". An instance covers a source that is a creature and doesn't have its subtype.
    pub protection_creatures_without: SubtypeSet,
    /// Protection from creatures that have a subtype (CR 702.16a), one instance for each subtype here: "protection from creatures of
    /// the chosen type". A source with the subtype that is no creature (a Kindred card) is not covered, as `protection_subtypes` covers it.
    pub protection_creatures_of: SubtypeSet,
    /// Protection from objects with any of these mana values (CR 702.16a, 202.3): "protection from mana value 3 or greater",
    /// "from each mana value of the chosen quality" (odd or even), "from each mana value other than the chosen number", "from each
    /// mana value among artifacts you control".
    pub protection_mana_values: ManaValueSet,
    /// It is a spell on the stack (CR 112.1), not a card or a permanent: what "protection from spells" is about.
    pub spell: bool,
    /// Protection from spells that are one or more colors (CR 702.16a): Emrakul, the Aeons Torn.
    pub protection_colored_spells: bool,
    /// Protection from spells of these card types (CR 702.16a, 112.1): "protection from instant spells and from sorcery spells". An
    /// ability of such a card, which is no spell, is not covered.
    pub protection_spell_types: TypeSet,
    /// Protection from snow (CR 702.16a, 205.4a): from every source that has the snow supertype, permanent, spell or card.
    pub protection_snow: bool,
    /// A permanent with a corruption counter on it (CR 122.1), or one that had one as it last was: what Geyadrone Dihada's protection
    /// is about. Of the object, not of its values, as `spell` is.
    pub corrupted: bool,
    /// "Protection from permanents with corruption counters on them" (CR 702.16a): Geyadrone Dihada.
    pub protection_corrupted: bool,
    /// A permanent with the Ring-bearer designation (CR 701.54b, `Query::is_ring_bearer`), any player's, or one that had it as it
    /// last was: what protection from Ring-bearers is about. Of the object, not of its values, as `corrupted` is.
    pub ring_bearer: bool,
    /// "Protection from Ring-bearers" (CR 702.16a, 701.54b): Lord of the Nazgûl gives it.
    pub protection_ring_bearers: bool,
    /// "Protection from spells" (CR 702.16a), of any kind and color: Emrakul, the World Anew.
    pub protection_spells: bool,
    /// "Protection from permanents that were cast this turn" (CR 702.16a): Emrakul, the World Anew. Whether a source was is in the
    /// turn's history, not among its characteristics, so `protected_from` doesn't answer it: what judges a source against a
    /// protection in the rules asks `layers::cast_this_turn_barred` beside it.
    pub protection_cast_this_turn: bool,
    /// Protection from everything (CR 702.16e): from every source, whatever it is.
    pub protection_everything: bool,
    /// Protection from objects with this name (CR 702.16a, 201.2a): "protection from the chosen card name" (Runed Halo). One
    /// name, which one permanent's text chose: what the rules ask a player's protection, they ask of each permanent that gives
    /// one apart, so several names are several answers (`Game::player_protection_names` lists them). Only a
    /// player has it so far: what copies a creature's protections (Concerted Effort, Death-Mask Duplicant) does not read it.
    pub protection_name: Option<&'static str>,
    /// Its "hexproof from [quality]" abilities (CR 702.11d). Each is a hexproof ability (702.11e): what takes hexproof away
    /// takes them, and what lets a player target as though there were no hexproof lets them target past these too.
    pub hexproof_from: HexproofFrom,
    /// How many times it has "attacks each combat if able" (CR 508.1d): each instance of the ability, printed or gained, is a
    /// requirement of its own on a declaration of attackers.
    pub must_attack: u32,
    /// Its total toxic value (CR 702.164b): the sum of the N of every toxic N it has, printed and granted, 0 for none.
    /// Combat damage it deals a player gives that many poison counters as well (CR 702.164c, 120.3g).
    pub toxic: u16,
    /// How many instances of riot it has (CR 702.136b), printed and granted: each one is a replacement of its own as it
    /// enters (CR 702.136a, 614.12), its choice made separately.
    pub riot: u16,
    pub abilities: [Option<AbilityRef>; MAX_ABILITIES],
    /// Whether it has no mana cost (CR 118.6, 707.9b), and whether a continuous effect set its name (CR 612.8): it has `name` alone then,
    /// and none of the names it had.
    pub name_and_cost: NameAndCost,
    /// It lost all its abilities in layer 6 (CR 613.1f): its own static abilities apply no more, from the point the loss
    /// applied, and none of the rules its card prints (`Query::lost_all_abilities`). Abilities granted after keep it.
    pub lost_all: bool,
    /// Another's effect set its land subtypes (CR 305.7): it lost the abilities its rules text and copy effects give it,
    /// from the point the effect applied in layer 4 (`set_land_subtypes`).
    pub text_lost: bool,
    /// The keyword abilities a static ability says it can't have (CR 113.11, `StaticDef::cant_have`), noted in layer 6 as it applies:
    /// what applies later gives none of them. Those a resolved effect bans are not here (`EffectKind::CantHaveKeywords`).
    pub cant_have: Keywords,
}

/// The words `id`'s text has now (CR 612): the ones its copiable values changed (a token made by changed text, its printed
/// text, CR 612.4, 707.2), then the text-changing effects on it in the order they apply to its text (`text_changes`).
/// Printed, for nearly every object. An object that has ceased to be itself - changed zones or ceased to exist - has the
/// words it last had (CR 400.7, 113.7a, 608.2h): a fetch land sacrificed to its own ability searches for the land types
/// its text named, and the delayed ability of a High Tide whose "Island" was changed to "Swamp" watches Swamps once High
/// Tide is in the graveyard.
pub fn words(cards: &CardTable, state: &GameState, id: ObjectId) -> Words {
    if let Some(last) = state.last_known(id).or_else(|| state.phased_last_known(id)) {
        return last.words;
    }
    current_words(cards, state, id)
}

/// The words an exception's text that `is` picks was given in, on an object with the copiable values `copy` or on a component of the
/// merged permanent they are of (`Copiable::with_text_in`): printed, for nearly every one.
pub(crate) fn words_given_in(state: &GameState, copy: &Copiable, is: impl Fn(CardId) -> bool) -> Words {
    std::iter::once(copy).chain(state.merged_sources(copy)).find_map(|v| v.worded_texts().find(|&(text, _)| is(text))).map_or(Words::NONE, |(_, words)| words)
}

/// The words of the text `text` a copy effect's exception gave `id` (CR 612.1, 707.9a), for the ability of that text to read: those of
/// the text that quoted it as it gave it (`Copiable::with_text_in`), then those of the object, as `Query::words` gives them. A
/// Dollhouse of Horrors whose "Construct" was changed to "Bear" makes a token that counts Bears, and so does a copy of the token.
/// An object has one such text of a card at most: the one card that gives one in its own words, Dollhouse, copies cards alone.
pub fn exception_words(q: &dyn LayerQuery, id: ObjectId, text: &'static CardDef) -> Words {
    exception_words_after(q.cards(), q.state(), id, text, q.words(id))
}

/// `exception_words` for a reader that has the object's own words (`words`) from somewhere else than a `LayerQuery`.
pub fn exception_words_after(cards: &CardTable, state: &GameState, id: ObjectId, text: &'static CardDef, words: Words) -> Words {
    let obj = state.obj(id);
    let given = obj.copy.as_ref().map_or(Words::NONE, |copy| words_given_in(state, copy, |card| std::ptr::eq(cards.get(card), text)));
    // An exchange of its text box left it the exception's text (`Copiable::rules_text`), in the words it had.
    after(given, if obj.text == 0 { words } else { own_words(cards, state, id) })
}

/// Current words for projected characteristics, separate from a phased-out source's expected-zone information.
pub fn current_words(cards: &CardTable, state: &GameState, id: ObjectId) -> Words {
    let obj = state.obj(id);
    let copy = if obj.face_down_values().is_some() { obj.face_down_copy() } else { obj.copy.as_ref() };
    // A text box it got in an exchange says what it said then (CR 701.12h), under the changes made to this object since.
    if let Some((values, _)) = state.held_text(obj) {
        return after(values.words, exchanged_changes(cards, state, id, cards.current(obj), copy).1);
    }
    own_words(cards, state, id)
}

/// `current_words` of the text its own copiable values give `id`, whatever text box it got in an exchange.
fn own_words(cards: &CardTable, state: &GameState, id: ObjectId) -> Words {
    let obj = state.obj(id);
    let copy = if obj.face_down_values().is_some() { obj.face_down_copy() } else { obj.copy.as_ref() };
    let base = copy.map_or(Words::NONE, |c| c.words);
    if !state.text_changed {
        return base;
    }
    after(base, text_changes(cards, state, id, cards.current(obj), copy))
}

/// The text changes of an object whose text box was exchanged (`GameState::held_text`): what they make of its type line, which is no
/// part of the text box, and of the text box it got. An exchange and a change of its text are both applied in layer 3 in timestamp order
/// (CR 613.1c, 613.7): one made before the exchange changed the text that is gone, and none of what took its place (CR 612.5).
pub fn exchanged_changes(cards: &CardTable, state: &GameState, id: ObjectId, card: CardId, copy: Option<&Copiable>) -> (Words, Words) {
    if !state.text_changed {
        return (Words::NONE, Words::NONE);
    }
    let since = state.text_held(id).map_or(0, |e| e.timestamp);
    let before = changes_of(state, id, |t| t < since, || cards.text_words(state, state.obj(id), card, copy, None));
    let later = changes_of(state, id, |t| t >= since, || cards.text_words(state, state.obj(id), card, copy, state.held_text(state.obj(id))));
    (after(before, later), later)
}

/// `changes` after the copiable values' words `base`.
fn after(base: Words, changes: Words) -> Words {
    if changes.is_printed() {
        base
    } else if base.is_printed() {
        changes
    } else {
        base.then(changes)
    }
}

/// The text-changing effects on `id` (`EffectKind::ChangeText`, CR 612.1, layer 3) in the order they apply to its text
/// (CR 613.7, 613.8, `Words::ordered`), when `card` is the definition it has and `copy` its copiable values: they are judged
/// on the words of that text (`CardTable::text_words`) as the copiable values' words make them, and apply after those
/// (CR 612.4, 707.2: a token's text is what the text that made it said, its printed text, no change in the order). The one
/// order of an object's text changes: `current_words` reads its words through it, and the layers change its type line and
/// the words of its printed keywords with it in layer 3 (CR 613.1c), so the two never read the object two ways.
///
/// Free in a game with no text change, and nearly so for an object with one, or with changes none of which could depend
/// on another (none's word is another's): the text is read only where the order could turn on it.
pub fn text_changes(cards: &CardTable, state: &GameState, id: ObjectId, card: CardId, copy: Option<&Copiable>) -> Words {
    if !state.text_changed {
        return Words::NONE;
    }
    changes_of(state, id, |_| true, || cards.text_words(state, state.obj(id), card, copy, None))
}

/// The text changes on `id` with a timestamp `when` takes, in the order they apply to the text of the words `text` reads.
fn changes_of(state: &GameState, id: ObjectId, when: impl Fn(u32) -> bool, text: impl FnOnce() -> WordSet) -> Words {
    let mut first = None;
    let mut changes: Vec<(u32, Word, Word)> = Vec::new();
    for e in &state.effects {
        if let EffectKind::ChangeText { from, to } = e.kind
            && e.affected == id
            && when(e.timestamp)
        {
            match first {
                None => first = Some((e.timestamp, from, to)),
                Some(one) => {
                    if changes.is_empty() {
                        changes.push(one);
                    }
                    changes.push((e.timestamp, from, to));
                }
            }
        }
    }
    let Some((_, from, to)) = first else { return Words::NONE };
    if changes.is_empty() {
        return Words::NONE.changed(from, to);
    }
    // CR 613.7: timestamp order, the effects made at once in the order made.
    changes.sort_by_key(|&(timestamp, _, _)| timestamp);
    let pairs: Vec<(Word, Word)> = changes.iter().map(|&(_, from, to)| (from, to)).collect();
    // A change can wait only for one whose word is its own or makes its own (`Words::ordered`).
    let could_wait = pairs.iter().enumerate().any(|(i, a)| pairs.iter().enumerate().any(|(j, b)| i != j && (a.0 == b.0 || a.0 == b.1)));
    if !could_wait {
        return pairs.iter().fold(Words::NONE, |words, &(from, to)| words.changed(from, to));
    }
    Words::NONE.ordered(text(), &pairs)
}

/// The text box `id` has now, as an exchange gives it to another object (CR 612.5, 701.12h: "the previous rules text"): the values whose
/// rules text it is and those of a merged permanent's other components, for `GameState::text_box_push`. The text its copiable values
/// give it - the face, the flipped half and the unlocked doors it has - or the one it got in an earlier exchange, in the words its text
/// changes made it say (CR 612.1). What an effect gave it is no part of it, an exception of a copy included (`Copiable::rules_text`),
/// nor is what the rules let a face-down permanent do (`cantrip_rules::layers`).
pub fn text_box_of(cards: &CardTable, state: &GameState, id: ObjectId) -> (Copiable, Vec<Copiable>) {
    let obj = state.obj(id);
    let copy = if obj.face_down_values().is_some() { obj.face_down_copy() } else { obj.copy.as_ref() };
    let card = cards.current(obj);
    if let Some((values, others)) = state.held_text(obj) {
        return in_words(*values, others.to_vec(), exchanged_changes(cards, state, id, card, copy).1);
    }
    let sources = copy.map_or(&[][..], |c| state.merged_sources(c));
    let others = sources.iter().map(|v| Copiable { card: cards.half_up(v.card, obj.flipped), ..v.rules_text() }).collect();
    let mut values = Copiable { card, ..copy.map_or(Copiable::of(card), Copiable::rules_text) };
    for door in cards.unlocked_door_ids(obj, card).into_iter().flatten() {
        values = values.with_text(door);
    }
    in_words(values, others, text_changes(cards, state, id, card, copy))
}

/// `text_box_of` the permanent `entering` would be, before it is one; `card` is the definition it enters with.
pub fn text_box_entering(cards: &CardTable, state: &GameState, entering: &crate::Entering, card: CardId) -> (Copiable, Vec<Copiable>) {
    let copy = entering.copy.or(state.obj(entering.object).copy);
    let changes = if enters_as_spell(state, entering.object) { text_changes(cards, state, entering.object, card, copy.as_ref()) } else { Words::NONE };
    let sources = copy.as_ref().map_or(&[][..], |c| state.merged_sources(c));
    let others = sources.iter().map(|v| Copiable { card: cards.half_up(v.card, entering.flipped), ..v.rules_text() }).collect();
    in_words(Copiable { card, ..copy.as_ref().map_or(Copiable::of(card), Copiable::rules_text) }, others, changes)
}

/// A text box with `changes` made to its words, over those it was in.
fn in_words(values: Copiable, others: Vec<Copiable>, changes: Words) -> (Copiable, Vec<Copiable>) {
    let changed = |v: Copiable| Copiable { words: after(v.words, changes), ..v };
    (changed(values), others.into_iter().map(changed).collect())
}

/// The card types an object of `def` has with copiable values `copy` (CR 707.2): the card's, or those a copy effect's
/// exception states instead ("except it's a 6/6 green Dinosaur creature", CR 707.9b, 205.1a; an instant or sorcery stays one),
/// with those an exception adds. One that states its creature types alone ("except it's a 4/4 black Zombie") leaves them. What
/// the layers start an object from (`cantrip_rules::layers`).
pub fn copiable_types(def: &CardDef, copy: Option<&Copiable>) -> TypeSet {
    let Some(c) = copy else { return def.types };
    TypeSet(kept_types(def, c).0 | c.extra_types.0)
}

/// The card types of `def`'s own the copy exceptions of `c` leave it (CR 205.1a): all of them, or, where one states its card
/// types, an instant's or sorcery's alone.
fn kept_types(def: &CardDef, c: &Copiable) -> TypeSet {
    if c.types_stated() { TypeSet(def.types.0 & TypeSet::of(&[CardType::Instant, CardType::Sorcery]).0) } else { def.types }
}

/// The subtypes of the type line an object of `def` has with copiable values `copy` (CR 707.2, 612.1): the card's, as the
/// copiable values' words make them (CR 612.4), or, where a copy effect's exception states the card types instead ("except
/// it's a 6/6 green Dinosaur creature", CR 707.9b), an instant's or sorcery's spell types alone, or, where it states the creature
/// types alone ("except it's a 4/4 black Zombie", CR 205.1a), all but its creature types; and those an exception adds that correspond
/// to a card type it has (`copiable_types`) - CR 205.3d, 707.9b: one that corresponds to none is not gained, and is not
/// part of its copiable values (a Glasspool Mimic that copies a crewed Vehicle is no Shapeshifter Rogue, even once it is
/// crewed itself, its ruling). What the layers start an object from, and the type line its text changes are judged on
/// (`text_changes`).
pub fn copiable_subtypes(def: &CardDef, copy: Option<&Copiable>) -> SubtypeSet {
    let Some(c) = copy else { return def.subtypes };
    let kept = if c.types_stated() {
        if def.types.0 & TypeSet::of(&[CardType::Instant, CardType::Sorcery]).0 != 0 {
            def.subtypes.iter().filter(|s| !s.is_creature_type()).fold(SubtypeSet::NONE, SubtypeSet::with)
        } else {
            SubtypeSet::NONE
        }
    } else if c.creature_types_stated() {
        c.words.subtypes(def.subtypes).minus(SubtypeSet::CREATURE_TYPES)
    } else {
        c.words.subtypes(def.subtypes)
    };
    let all = corresponding(c.extra_subtypes, copiable_types(def, copy)).union(kept);
    // Those only one of its faces gained are that face's by its own card types (`Copiable::one_face_subtypes`).
    let one_face = c.one_face_subtypes();
    if one_face.is_empty() { all } else { corresponding(one_face, kept_types(def, c)).union(all) }
}

/// The subtypes of `set` that correspond to one of `types` (CR 205.3d).
fn corresponding(set: SubtypeSet, types: TypeSet) -> SubtypeSet {
    set.iter().filter(|s| s.card_types().0 & types.0 != 0).fold(SubtypeSet::NONE, SubtypeSet::with)
}

/// `values` as a copy of them has them, without the subtypes their exceptions couldn't give (CR 205.3d, 707.9b: "an object
/// can't gain a subtype that doesn't correspond to one of that object's types", so it is no part of their copiable values and
/// no later exception's card type brings it back): Glasspool Mimic as a copy of a Vehicle is no Shapeshifter Rogue, and
/// Applied Geometry's Fractal creature copy of that Mimic is none either. `faces` are the definitions the values are over:
/// both of a double-faced object's own faces, each judged by itself (CR 707.8a), or the one definition they copy. A
/// subtype every face gained stays an exception over all of them, one that only one face gained becomes that face's
/// (`Copiable::one_face_subtypes`), and one that none did is gone.
///
/// Judged of the copiable values alone: a card type an effect gives or takes in the layers (a crewed Vehicle's, an animated
/// land's) is no part of them and counts for nothing (CR 707.2). Done as the values are taken for the next copy
/// (`Query::copiable_values`), where the exceptions that made them are all in and the next one's none, so the order one
/// exception names its types in never decides it.
pub fn settled_subtypes(values: Copiable, faces: &[&CardDef]) -> Copiable {
    let one_face = values.one_face_subtypes();
    if values.extra_subtypes.is_empty() && one_face.is_empty() {
        return values;
    }
    let named = values.extra_subtypes.union(one_face);
    // What each face has of them: those it gained, as it reads them.
    let gained = faces.iter().map(|def| {
        corresponding(values.extra_subtypes, copiable_types(def, Some(&values))).union(corresponding(one_face, kept_types(def, &values)))
    });
    let (mut every, mut any) = (named, SubtypeSet::NONE);
    for face in gained {
        every = every.minus(named.minus(face));
        any = any.union(face);
    }
    Copiable { extra_subtypes: every, ..values }.with_one_face_subtypes(any.minus(every))
}

/// Whether `id`, about to enter the battlefield, is a permanent spell becoming the permanent it becomes as it resolves
/// (CR 608.3), whose effects on it are those that permanent keeps (CR 400.7a):
/// - a card's spell on the stack whose own resolution is under way (a `FrameKind::Resolve` of its stack item in the agenda,
///   on the stack still or just taken off it): a permanent spell resolving (CR 608.3a), a bestowed Aura spell that
///   resolves as a creature spell (CR 702.103e, 608.3b), a mutating spell that does not merge (CR 608.3b). Not a spell
///   an effect puts onto the battlefield from the stack (Desertion's), a new object that keeps none of them (CR 400.7);
/// - or the token a copy of a permanent spell becomes (CR 608.3f), not yet in any zone, which the copy's effects were carried
///   to as it was made (`ops::token_entries`, for `ops::resolve_copy_as_token` alone): no other effect can name an
///   object not yet made (CR 611.2c), so a token an effect creates has none.
///
/// The one answer for whatever judges or makes the entering object (`ops::arrive`), its guards, and `words_for_entry`.
pub fn enters_as_spell(state: &GameState, id: ObjectId) -> bool {
    let obj = state.obj(id);
    if obj.token {
        return obj.zone.is(ZoneKind::Gone);
    }
    if !obj.zone.is(ZoneKind::Stack) {
        return false;
    }
    // Its stack item: on the stack, or the last it had there if its resolution has taken it off (`GameState::left_stack`).
    let item = state.stack.iter().find(|i| i.kind == StackKind::Spell && i.object == id).or_else(|| state.left_stack(id));
    item.is_some_and(|item| state.agenda.iter().any(|frame| matches!(frame.kind, FrameKind::Resolve { serial } if serial == item.serial)))
}

/// The stack item whose resolution is under way (CR 608), its instructions being carried out now; none between resolutions and
/// while a player takes an action. What it casts as it resolves goes on the stack above it, and it is still the one resolving
/// once that is done. For a trigger that asks what is causing the event it looks at (`cantrip_mechanics::champion`): the
/// history it sees ends before that event.
pub fn resolving_item(state: &GameState) -> Option<&StackItem> {
    let FrameKind::Resolve { serial } = state.agenda.last()?.kind else { return None };
    state.stack.iter().find(|item| item.serial == serial)
}

/// The words of the permanent as it would enter: its prospective copy values, then the text changes it carries as a
/// permanent spell (CR 400.7a, `enters_as_spell`), as every effect that changes its characteristics carries
/// (`ops::carry_effects`), never its old copy's words twice, in the order they apply to the text it enters with
/// (`text_changes`). Other old-zone text changes do not affect the new object.
pub fn words_for_entry(cards: &CardTable, state: &GameState, entering: &crate::Entering) -> Words {
    let obj = state.obj(entering.object);
    let copy = if obj.face_down_values().is_some() { obj.face_down_copy().copied() } else { entering.copy.or(obj.copy) };
    // A text box it has got as it enters is later than every change made to the spell (`exchanged_changes`).
    if let Some((values, _)) = state.text_box(entering.text) {
        return values.words;
    }
    let base = copy.map_or(Words::NONE, |c| c.words);
    if !state.text_changed || state.effects.is_empty() || !enters_as_spell(state, entering.object) {
        return base;
    }
    // The definition it enters with (`CardTable::current`, with the prospective copy values): a face-down one has its
    // face-down values', no text at all (CR 708.2a).
    let card = match (obj.face_down_values(), copy) {
        (Some(values), _) => values,
        (None, Some(c)) if !obj.own_faces(&c) => c.card,
        _ => cards.face(obj.card, obj.transformed),
    };
    let card = cards.half_up(card, entering.flipped);
    after(base, text_changes(cards, state, entering.object, card, copy.as_ref()))
}

/// The face-down values of an object turned face down before it enters the battlefield or is put on the stack (CR 708.3,
/// 708.4), if it was: a card has them for its copiable values until it does (`Obj::copy`), and a token is made with them. One
/// made as a copy of a face-down object, or entering as one, has that nameless 2/2's values too, but face up (CR 707.2).
pub fn turned_face_down(cards: &CardTable, obj: &Obj) -> Option<CardId> {
    if obj.token { obj.face_down_values() } else { obj.copy.map(|c| c.card).filter(|&card| cards.get(card).face_down) }
}

/// The copy values of a token of `card` (`def`) that a text with `words` makes (CR 612.4, 707.2): the colors and subtypes
/// the changed text names, and the name of a token named for its subtypes (CR 111.4, 612.2a). `None` for printed words: the
/// token is its definition. A double-faced token's own definition (an Incubator, CR 111.10i) keeps both faces, each under
/// the changed words. What a token creation is made with (`ops::create_tokens`), and what a replacement effect that makes
/// a token instead, or as well, sets with it (`Query::token_copy`, `TokenCreation::copy`).
pub fn token_values(def: &CardDef, card: CardId, words: Words) -> Option<Copiable> {
    if words.is_printed() {
        return None;
    }
    let values = Copiable { words, name: def.token_name_under(words), ..Copiable::of(card) };
    Some(if def.back.is_some() { values.own_faces_of(card) } else { values })
}

thread_local! {
    /// While the layers work out which object put each ability of one object's there (`noting_lent`): the abilities a
    /// physical donor lent it (`Chars::grant_ability_from`), by the characteristics they went into, their slot and the
    /// donor.
    static LENT: std::cell::RefCell<Option<Vec<(usize, usize, ObjectId)>>> = const { std::cell::RefCell::new(None) };
}

/// Runs `f`, noting which slots of the characteristics at `chars` (an address) an ability lent by a physical donor filled
/// (`Chars::grant_ability_from`), with the donor: what the layers keep in the acquisition of an ability another object
/// lent (`Acquired::donor`, CR 607.5: Agatha's Soul Cauldron, Koh, the Face Stealer), read only while they work it out, so
/// no characteristics carry it.
pub fn noting_lent(chars: usize, f: impl FnOnce()) -> Vec<(usize, ObjectId)> {
    let outer = LENT.with(|l| l.replace(Some(Vec::new())));
    f();
    let lent = LENT.with(|l| l.replace(outer)).unwrap_or_default();
    lent.into_iter().filter(|&(at, _, _)| at == chars).map(|(_, slot, donor)| (slot, donor)).collect()
}

impl Chars {
    /// What a player has of an object's characteristics: nothing, until their protection is written on it (CR 702.16,
    /// `PlayerProtectionRule::apply`). Only its protection is ever read.
    pub const PLAYER: Chars = Chars {
        card: CardId(0),
        text: CardId(0),
        name: "",
        types: TypeSet::NONE,
        supertypes: Supertypes { basic: false, legendary: false, snow: false, world: false },
        subtypes: SubtypeSet::NONE,
        colors: ColorSet::NONE,
        power: None,
        toughness: None,
        base_power: None,
        base_toughness: None,
        keywords: Keywords::NONE,
        protection: ColorSet::NONE,
        protection_spared: SparedProtection::NONE,
        protection_color_counts: ColorCounts::NONE,
        protection_players: 0,
        protection_types: TypeSet::NONE,
        protection_subtypes: SubtypeSet::NONE,
        protection_creatures_without: SubtypeSet::NONE,
        protection_creatures_of: SubtypeSet::NONE,
        protection_mana_values: ManaValueSet::NONE,
        spell: false,
        protection_colored_spells: false,
        protection_spell_types: TypeSet::NONE,
        protection_snow: false,
        corrupted: false,
        protection_corrupted: false,
        ring_bearer: false,
        protection_ring_bearers: false,
        protection_spells: false,
        protection_cast_this_turn: false,
        protection_everything: false,
        protection_name: None,
        hexproof_from: HexproofFrom::NONE,
        must_attack: 0,
        toxic: 0,
        riot: 0,
        abilities: [None; MAX_ABILITIES],
        name_and_cost: NameAndCost::PRINTED.with_no_cost(true),
        lost_all: false,
        text_lost: false,
        cant_have: Keywords::NONE,
    };

    /// Gives one ability the object `donor` lends, an instance of its own (CR 113.2c): with the others the same effect lends
    /// from that object, a linked group of its own (CR 607.5). `ObjectId::NONE` for one no object lends. With every slot taken
    /// it is given no more.
    pub fn grant_ability_from(&mut self, ability: AbilityRef, donor: ObjectId) {
        if let Some(slot) = self.abilities.iter().position(Option::is_none) {
            self.abilities[slot] = Some(ability);
            if donor != ObjectId::NONE {
                let at = self as *const Chars as usize;
                LENT.with(|l| {
                    if let Some(noted) = l.borrow_mut().as_mut() {
                        noted.push((at, slot, donor));
                    }
                });
            }
        }
    }
    /// The complete characteristics `last` kept (CR 400.7, 608.2h): expected-zone information, including a spell as it
    /// became cast (601.2i) and a permanent just before phasing out (702.26b).
    pub fn as_known(mut self, last: &LastKnown) -> Chars {
        self.card = last.card;
        self.text = last.text;
        self.name = last.name;
        self.name_and_cost = last.name_and_cost;
        self.supertypes = last.supertypes;
        self.types = last.types;
        self.subtypes = last.subtypes;
        self.colors = last.colors;
        self.power = last.power;
        self.toughness = last.toughness;
        self.base_power = last.base_power;
        self.base_toughness = last.base_toughness;
        self.keywords = last.keywords;
        self.toxic = last.toxic;
        // What an instance spares matters to an Aura attached to it alone (CR 702.16n), never to what was: its last-known
        // protection is every quality it had (`ops::last_known_from`).
        self.protection = last.protection;
        self.protection_spared = SparedProtection::NONE;
        self.protection_color_counts = last.protection_color_counts;
        self.protection_players = last.protection_players;
        self.protection_types = last.protection_types;
        self.protection_subtypes = last.protection_subtypes;
        self.protection_creatures_without = last.protection_creatures_without;
        self.protection_creatures_of = last.protection_creatures_of;
        self.protection_mana_values = last.protection_mana_values;
        self.spell = last.spell;
        self.protection_colored_spells = last.protection_colored_spells;
        self.protection_spell_types = last.protection_spell_types;
        self.protection_snow = last.protection_snow;
        self.corrupted = last.corrupted;
        self.protection_corrupted = last.protection_corrupted;
        self.ring_bearer = last.ring_bearer;
        self.protection_ring_bearers = last.protection_ring_bearers;
        self.protection_spells = last.protection_spells;
        self.protection_cast_this_turn = last.protection_cast_this_turn;
        self.protection_everything = last.protection_everything;
        self.protection_name = last.protection_name;
        self.hexproof_from = last.hexproof_from;
        self.must_attack = last.must_attack;
        self.abilities = last.abilities;
        self
    }

    pub fn is(&self, t: CardType) -> bool {
        self.types.has(t)
    }

    /// Whether one of its names is `name` (CR 201.2a): a card written "A // B" has both of them (CR 709.4a), a Room on the
    /// battlefield those of its unlocked doors, which `name` already says (CR 709.5), and an object whose name an effect set only
    /// that one (CR 612.8). One with no name, face down (CR 708.2a), is named nothing.
    pub fn is_named(&self, name: &str) -> bool {
        !self.name.is_empty() && (self.name == name || (!self.name_set() && self.name.split(" // ").any(|one| one == name)))
    }

    /// Whether it has no mana cost (CR 118.6, 707.9b): a copy that says so, whatever the card it copies prints. Its mana value is 0.
    #[inline]
    pub fn no_cost(&self) -> bool {
        self.name_and_cost.no_cost()
    }

    /// Whether a continuous effect set its name (`set_name`).
    #[inline]
    pub fn name_set(&self) -> bool {
        self.name_and_cost.name_set()
    }

    /// "Named [name]" (CR 612.8, layer 3): an effect sets its name, and it has none of the names it had (a split card's halves, a Room's
    /// doors).
    pub fn set_name(&mut self, name: &'static str) {
        self.name = name;
        self.name_and_cost = self.name_and_cost.with_name_set(true);
    }

    /// "With power greater than its base power": Kutzil, Malamet Exemplar, Ms. Marvel, Elastic Ally and Baird, Argivian
    /// Recruiter print it. An object with no power has neither.
    pub fn power_above_base(&self) -> bool {
        matches!((self.power, self.base_power), (Some(power), Some(base)) if power > base)
    }

    /// "With base power and toughness [power]/[toughness]" (CR 208.4b): both as `base_power` says, whatever counters and other
    /// effects have made of its power and toughness since. An object with no power or toughness has neither.
    pub fn has_base_power_and_toughness(&self, power: i32, toughness: i32) -> bool {
        self.base_power == Some(power) && self.base_toughness == Some(toughness)
    }

    pub fn has(&self, k: Keyword) -> bool {
        self.keywords.has(k)
    }

    /// Whether it has any protection (CR 702.16a) - a quality `protected_from` or `protected_from_by` reads: from a color,
    /// a number of colors, a player, a card type, a subtype, creatures without one, a mana value, snow, corruption counters, Ring-bearers, colored spells or everything.
    pub fn has_protection(&self) -> bool {
        self.protection_reads_source() || self.protection_players != 0 || self.protection_everything
    }

    /// Whether some of its protection is from a characteristic of the source (CR 702.16a), which only the source's own
    /// characteristics answer: not from a player or from everything alone (`protected_from_all_of`).
    pub fn protection_reads_source(&self) -> bool {
        !self.protection.is_empty()
            || !self.protection_spared.is_empty()
            || !self.protection_color_counts.is_empty()
            || self.protection_name.is_some()
            || self.protection_types != TypeSet::NONE
            || self.protection_subtypes != SubtypeSet::NONE
            || !self.protection_creatures_without.is_empty()
            || !self.protection_creatures_of.is_empty()
            || !self.protection_mana_values.is_empty()
            || self.protection_colored_spells
            || self.protection_spell_types != TypeSet::NONE
            || self.protection_snow
            || self.protection_corrupted
            || self.protection_ring_bearers
            || self.protection_spells
            || self.protection_cast_this_turn
    }

    /// Whether its protection covers every source `controller` controls, whatever its characteristics: from everything (CR
    /// 702.16j) or from that player (CR 702.16k).
    pub fn protected_from_all_of(&self, controller: PlayerId) -> bool {
        self.protection_everything || self.protection_players & (1 << controller.0) != 0
    }

    /// Whether its protection covers a source with these characteristics (CR 702.16a): a color it is protected
    /// from, its number of colors, a card type, a subtype, creatures without one, a mana value, snow, corruption counters, or being a Ring-bearer. `mana_value` is the source's,
    /// worked out only when the protection reads it.
    pub fn protected_from(&self, source: &Chars, mana_value: impl FnOnce() -> u32) -> bool {
        self.covers(self.protection_colors(), self.protection_card_types(), source, mana_value)
    }

    /// Whether protection from `colors` and `types` and its other qualities covers `source` (CR 702.16a).
    fn covers(&self, colors: ColorSet, types: TypeSet, source: &Chars, mana_value: impl FnOnce() -> u32) -> bool {
        self.protection_everything
            || colors.intersects(source.colors)
            || self.protection_color_counts.has(source.colors)
            || self.protection_name.is_some_and(|name| source.is_named(name))
            || types.0 & source.types.0 != 0
            || self.protection_subtypes.intersects(source.subtypes)
            || (source.is(CardType::Creature) && !self.protection_creatures_without.minus(source.subtypes).is_empty())
            || (source.is(CardType::Creature) && self.protection_creatures_of.intersects(source.subtypes))
            || (!self.protection_mana_values.is_empty() && self.protection_mana_values.has(mana_value()))
            || (self.protection_colored_spells && source.spell && !source.colors.is_empty())
            || (source.spell && source.types.0 & self.protection_spell_types.0 != 0)
            || (self.protection_snow && source.supertypes.snow)
            || (self.protection_corrupted && source.corrupted)
            || (self.protection_ring_bearers && source.ring_bearer)
            || (self.protection_spells && source.spell)
    }

    /// Whether its protection covers a source with these characteristics controlled by `controller` (CR 702.16a):
    /// its colors, how many they are, or the player controlling it.
    pub fn protected_from_by(&self, source: &Chars, mana_value: impl FnOnce() -> u32, controller: PlayerId) -> bool {
        self.protected_from(source, mana_value) || self.protection_players & (1 << controller.0) != 0
    }

    /// The qualities `protected_from_by` finds such a source to have that it has protection from, each a protection ability of
    /// its own (CR 702.16h) and so a prevention effect of its own (CR 702.16e, 615.13), however many instances there are of one
    /// (CR 702.16m).
    pub fn protections_from(&self, source: &Chars, mana_value: u32, controller: PlayerId) -> Vec<ProtectionQuality> {
        use ProtectionQuality as Q;
        let mut from = Vec::new();
        let mut covers = |covers: bool, quality: Q| {
            if covers {
                from.push(quality);
            }
        };
        covers(self.protection_everything, Q::Everything);
        covers(self.protection_players & (1 << controller.0) != 0, Q::Player(controller));
        for color in source.colors.iter() {
            covers(self.protection_colors().has(color), Q::Color(color));
        }
        let counted = match source.colors.iter().count() {
            0 => Q::Colorless,
            1 => Q::Monocolored,
            _ => Q::Multicolored,
        };
        covers(self.protection_color_counts.has(source.colors), counted);
        covers(self.protection_name.is_some_and(|name| source.is_named(name)), Q::Name);
        let types = self.protection_card_types();
        for t in CardType::ALL {
            covers(types.has(t) && source.types.has(t), Q::Type(t as u8));
        }
        for s in self.protection_subtypes.iter() {
            covers(source.subtypes.has(s), Q::Subtype(s));
        }
        if source.is(CardType::Creature) {
            for s in self.protection_creatures_without.minus(source.subtypes).iter() {
                covers(true, Q::CreaturesWithout(s));
            }
            for s in self.protection_creatures_of.iter() {
                covers(source.subtypes.has(s), Q::CreaturesOf(s));
            }
        }
        covers(!self.protection_mana_values.is_empty() && self.protection_mana_values.has(mana_value), Q::ManaValue);
        covers(self.protection_colored_spells && source.spell && !source.colors.is_empty(), Q::ColoredSpells);
        for t in CardType::ALL {
            covers(source.spell && self.protection_spell_types.has(t) && source.types.has(t), Q::SpellType(t as u8));
        }
        covers(self.protection_snow && source.supertypes.snow, Q::Snow);
        covers(self.protection_corrupted && source.corrupted, Q::Corrupted);
        covers(self.protection_ring_bearers && source.ring_bearer, Q::RingBearers);
        covers(self.protection_spells && source.spell, Q::Spells);
        debug_assert_eq!(from.is_empty(), !self.protected_from_by(source, || mana_value, controller), "protected_from_by and the qualities agree");
        from
    }

    /// Whether its protection takes the attached `attachment`, with these characteristics, controlled by `controller` and attached since
    /// `since` says, off it as a state-based action (CR 702.16c-d, 704.5m-n): `protected_from_by`, less the instances that don't remove
    /// it (CR 702.16n-p) - another instance from the same quality still does. Those that spare Auras spare no Equipment, and those that
    /// spare what is already attached both, but nothing else (a Fortification).
    pub fn protection_removes(&self, attachment: ObjectId, source: &Chars, mana_value: impl FnOnce() -> u32, controller: PlayerId, since: impl FnOnce() -> u32) -> bool {
        let spared = &self.protection_spared;
        let (aura, equipment) = (source.has_subtype(Subtype::Aura), source.has_subtype(Subtype::Equipment));
        let (colors, types) = if aura { spared.removing(attachment) } else { (spared.aura_colors(), spared.types()) };
        let already = if aura || equipment { spared.removing_since(since, controller) } else { spared.colors() };
        self.covers(ColorSet(self.protection.0 | colors.0 | already.0), TypeSet(self.protection_types.0 | types.0), source, mana_value)
            || self.protection_players & (1 << controller.0) != 0
    }

    /// Every color it has protection from (CR 702.16a), whatever the instances spare.
    pub fn protection_colors(&self) -> ColorSet {
        ColorSet(self.protection.0 | self.protection_spared.colors().0)
    }

    /// Every card type it has protection from (CR 702.16a), whatever the instances spare.
    pub fn protection_card_types(&self) -> TypeSet {
        TypeSet(self.protection_types.0 | self.protection_spared.types().0)
    }

    /// Protection from `colors` and `types` that doesn't remove `spares` (CR 702.16n-p, layer 6): "Enchanted creature has
    /// protection from black. This effect doesn't remove this Aura."
    pub fn protect_sparing(&mut self, colors: ColorSet, types: TypeSet, spares: Spares) {
        self.protection_spared.add(colors, types, spares);
    }

    /// Protection from each mana value in `values` (CR 702.16a, 202.3, layer 6), beside any it has (CR 702.16j): together the
    /// instances cover what any of them does.
    pub fn protect_from_mana_values(&mut self, values: ManaValueSet) {
        self.protection_mana_values = self.protection_mana_values.union(values);
    }

    /// "Loses all abilities" (CR 613.1f): every ability it has now goes, keywords, protections and "hexproof from"
    /// included. What is granted after it, in timestamp order, it keeps (CR 613.7).
    pub fn lose_all_abilities(&mut self) {
        self.clear_abilities();
        self.lost_all = true;
    }

    /// "Loses protection" (CR 702.16a, 613.1f): every protection ability it has now goes, from every quality (CR 702.16j) and with
    /// every "this effect doesn't remove" (CR 702.16n). What is granted after it, in timestamp order, it keeps (CR 613.7).
    pub fn lose_protection(&mut self) {
        self.protection = ColorSet::NONE;
        self.protection_spared = SparedProtection::NONE;
        self.protection_color_counts = ColorCounts::NONE;
        self.protection_players = 0;
        self.protection_types = TypeSet::NONE;
        self.protection_subtypes = SubtypeSet::NONE;
        self.protection_creatures_without = SubtypeSet::NONE;
        self.protection_creatures_of = SubtypeSet::NONE;
        self.protection_mana_values = ManaValueSet::NONE;
        self.protection_colored_spells = false;
        self.protection_spell_types = TypeSet::NONE;
        self.protection_snow = false;
        self.protection_corrupted = false;
        self.protection_ring_bearers = false;
        self.protection_spells = false;
        self.protection_cast_this_turn = false;
        self.protection_everything = false;
        self.protection_name = None;
    }

    fn clear_abilities(&mut self) {
        self.keywords = Keywords::NONE;
        self.lose_protection();
        self.hexproof_from = HexproofFrom::NONE;
        self.must_attack = 0;
        self.toxic = 0;
        self.riot = 0;
        self.abilities = [None; MAX_ABILITIES];
    }

    /// "[This land] is a [basic land type]" (CR 305.7, layer 4): an effect that sets a land's subtype to basic land
    /// types. It has `types`' land types and no other (its other subtypes, an animated land's creature types, stay), and it
    /// loses the abilities its rules text and copy effects give it - every ability it has in layer 4, before any effect
    /// grants one in layer 6. The mana ability of each basic land type follows from the type in layer 6 (CR 305.6), and
    /// abilities other effects grant come after. Its card types and supertypes are not changed. For a static ability made
    /// with `sets_land_subtypes`, whose `apply` this is, and for a resolved effect's `EffectKind::SetLandType`, which the layers
    /// apply with it: the layers read that flag to know which lands lost their rules
    /// text, and so which of their static abilities, replacement effects and other printed rules no longer apply.
    /// Called from any other static ability, the land would lose the abilities among its abilities but keep those rules.
    /// Nothing for an object that is not a land: land types belong to lands (CR 205.3d).
    pub fn set_land_subtypes(&mut self, types: SubtypeSet) {
        if !self.is(CardType::Land) {
            return;
        }
        self.subtypes = self.subtypes.minus(SubtypeSet::LAND_TYPES).union(types);
        self.clear_abilities();
        self.text_lost = true;
    }

    /// The most creatures that may block it (CR 509.1b): one for "can't be blocked by more than one creature", otherwise
    /// any number (`usize::MAX`: any count of creatures there can be). With a minimum above it (menace as well), it can't be
    /// blocked at all.
    pub fn maximum_blockers(&self) -> usize {
        if self.has(Keyword::CantBeBlockedByMoreThanOne) { 1 } else { usize::MAX }
    }

    /// The fewest creatures that may block it (CR 509.1b): menace's two, "except by three or more creatures"'s three, "except
    /// by six or more creatures"'s six, the highest of them when it has several, otherwise one. A creature blocked by
    /// fewer, but at least one, is not blocked legally.
    pub fn minimum_blockers(&self) -> usize {
        if self.has(Keyword::CantBeBlockedExceptBySixOrMore) {
            6
        } else if self.has(Keyword::CantBeBlockedExceptByThreeOrMore) {
            3
        } else if self.has(Keyword::Menace) {
            2
        } else {
            1
        }
    }

    pub fn has_subtype(&self, s: Subtype) -> bool {
        self.subtypes.has(s)
    }

    pub fn abilities(&self) -> impl Iterator<Item = AbilityRef> + '_ {
        self.abilities.iter().flatten().copied()
    }

    /// Which instance of its ability the `nth` of `abilities()` is: how many before it are that same ability (0 for the
    /// first). Two instances of one ability work apart where the rules say so (CR 702.154d, `Event::PaidToAttack`).
    pub fn instance(&self, nth: usize) -> u8 {
        let Some(this) = self.abilities().nth(nth) else { return 0 };
        u8::try_from(self.abilities().take(nth).filter(|a| *a == this).count()).unwrap_or(u8::MAX)
    }

    pub fn ability_count(&self) -> usize {
        self.abilities.iter().flatten().count()
    }
}
