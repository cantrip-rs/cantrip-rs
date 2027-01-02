//! CR 113.11: "loses hexproof and shroud and can't have hexproof or shroud" (`EffectKind::CantHaveKeywords`, Arcane Lighthouse), on
//! test-only cards: nothing gives the object the ability while the effect lasts, whatever the timestamps; what is no effect of
//! a spell or ability that resolved meanwhile gives it again once it ends.
use super::*;
use crate::Game as RulesGame;

const YOU: PlayerId = PlayerId(0);
const HEXPROOF: Keywords = Keywords::of(&[Keyword::Hexproof]);
const FLYING: Keywords = Keywords::of(&[Keyword::Flying]);
const BANNED: Keywords = Keywords::of(&[Keyword::Hexproof, Keyword::Shroud]);

fn a_creature(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
    c.is(CardType::Creature)
}
fn a_creature_with_hexproof(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
    c.is(CardType::Creature) && c.has(Keyword::Hexproof)
}

static BEAR: CardDef = CardDef { name: "Cant have bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };
/// Hexproof, shroud, hexproof from monocolored and flying.
static GUARDED: CardDef = CardDef {
    name: "Cant have guarded",
    keywords: Keywords::of(&[Keyword::Hexproof, Keyword::Shroud, Keyword::Flying]),
    hexproof_from: HexproofFrom::MONOCOLORED,
    ..BEAR
};
/// "Creatures have hexproof."
static GIVER: CardDef = CardDef {
    name: "Cant have giver",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, a_creature, |_, _, c| c.keywords = c.keywords.with(Keyword::Hexproof), "Creatures have hexproof.")],
    ..CardDef::BLANK
};
/// "Creatures with hexproof have flying."
static READER: CardDef = CardDef {
    name: "Cant have reader",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, a_creature_with_hexproof, |_, _, c| c.keywords = c.keywords.with(Keyword::Flying), "Creatures with hexproof have flying.")],
    ..CardDef::BLANK
};

/// "Creatures you control have flying. Creatures your opponents control lose flying and can't have or gain flying."
static ARCHETYPE: CardDef = CardDef {
    name: "Cant have archetype",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(2),
    statics: &[
        static_ability(Layer::Ability, |q, me, it, c| c.is(CardType::Creature) && q.controller(it) == q.controller(me), |_, _, c| c.keywords = c.keywords.with(Keyword::Flying), "Creatures you control have flying."),
        static_ability(Layer::Ability, |q, me, it, c| c.is(CardType::Creature) && q.controller(it) != q.controller(me), |_, _, _| {}, "Creatures your opponents control lose flying and can't have or gain flying.")
            .cant_have(FLYING),
    ],
    ..CardDef::BLANK
};
/// "Creatures with flying have reach."
static SPOTTER: CardDef = CardDef {
    name: "Cant have spotter",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, |_, _, _, c| c.is(CardType::Creature) && c.has(Keyword::Flying), |_, _, c| c.keywords = c.keywords.with(Keyword::Reach), "Creatures with flying have reach.")],
    ..CardDef::BLANK
};
/// "Creatures have flying."
static WINGS: CardDef = CardDef {
    name: "Cant have wings",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, a_creature, |_, _, c| c.keywords = c.keywords.with(Keyword::Flying), "Creatures have flying.")],
    ..CardDef::BLANK
};

fn cx(g: &mut RulesGame) -> Cx<'_> {
    Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn game() -> RulesGame {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &GUARDED, &GIVER, &READER, &ARCHETYPE, &SPOTTER, &WINGS])));
    RulesGame::new(cards, &crate::Setup { decks: vec![vec![cards.id_of(&BEAR); 20]; 2], ..Default::default() })
}

fn put(g: &mut RulesGame, card: &'static CardDef) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(card), YOU, Zone::BATTLEFIELD));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| o.timestamp = timestamp);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

/// As `put`, under the other player's control.
fn put_theirs(g: &mut RulesGame, card: &'static CardDef) -> ObjectId {
    let id = put(g, card);
    g.state.update_obj(id, |o| (o.owner, o.controller) = (PlayerId(1), PlayerId(1)));
    id
}

fn effect(g: &mut RulesGame, on: ObjectId, kind: EffectKind, duration: Duration) {
    cantrip_api::Game::add_effect(&mut cx(g), on, on, kind, duration);
}

fn ban(g: &mut RulesGame, on: ObjectId) {
    effect(g, on, EffectKind::CantHaveKeywords(BANNED), Duration::EndOfTurn);
}

fn turn_ends(g: &mut RulesGame) {
    g.state.effects_retain(|e| e.duration != Duration::EndOfTurn);
}

fn has(g: &RulesGame, id: ObjectId, keyword: Keyword) -> bool {
    g.chars(id).has(keyword)
}

/// Its own text's, a static ability's from before and from after, and a keyword counter's (CR 122.1b): none is had while the effect
/// lasts, "hexproof from [quality]" among them (CR 702.11e), and every one is again once it ends. Another keyword and another
/// creature are left alone, and `revert` takes the effect back.
#[test]
fn what_is_no_resolved_effect_of_the_meantime_comes_back() {
    for (case, older, newer, counter, printed) in [
        ("printed", false, false, false, true),
        ("a static ability from before", true, false, false, false),
        ("a static ability from after", false, true, false, false),
        ("a counter", false, false, true, false),
        ("all of them", true, true, true, true),
    ] {
        let mut g = game();
        let other = put(&mut g, &GUARDED);
        let it = put(&mut g, if printed { &GUARDED } else { &BEAR });
        if older {
            put(&mut g, &GIVER);
        }
        let mark = g.state.mark();
        ban(&mut g, it);
        if newer {
            put(&mut g, &GIVER);
        }
        if counter {
            crate::counters::put(&mut cx(&mut g), it, CounterKind::Hexproof, 1, YOU, crate::counters::How::Effect);
        }
        let now = g.chars(it);
        assert!(!now.has(Keyword::Hexproof) && !now.has(Keyword::Shroud) && now.hexproof_from == HexproofFrom::NONE, "{case}");
        assert_eq!(now.has(Keyword::Flying), printed, "{case}: another keyword stays");
        assert!(has(&g, other, Keyword::Hexproof) && has(&g, other, Keyword::Shroud), "{case}: another creature has its own");
        turn_ends(&mut g);
        assert!(has(&g, it, Keyword::Hexproof), "{case}: it has it again");
        assert_eq!((has(&g, it, Keyword::Shroud), g.chars(it).hexproof_from != HexproofFrom::NONE), (printed, printed), "{case}");
        g.state.revert(mark);
        assert_eq!(has(&g, it, Keyword::Hexproof), older || printed, "{case}: the effect is undone");
    }
}

/// A "hexproof from [quality]" counter (CR 122.1b, 702.11d) gives that ability and not hexproof: one kind adds to another, it is
/// lost to "loses all abilities" from after it and kept over one from before (CR 613.7c), and a ban on hexproof covers it
/// (CR 702.11e) for as long as it lasts.
#[test]
fn a_hexproof_from_counter_gives_that_variant() {
    let mut g = game();
    let [it, other, stripped_first] = [(); 3].map(|()| put(&mut g, &BEAR));
    let counter = |g: &mut RulesGame, on, kind| crate::counters::put(&mut cx(g), on, kind, 1, YOU, crate::counters::How::Effect);
    counter(&mut g, it, CounterKind::HexproofFromMonocolored);
    assert_eq!((g.chars(it).hexproof_from, has(&g, it, Keyword::Hexproof)), (HexproofFrom::MONOCOLORED, false));
    assert_eq!(g.chars(other).hexproof_from, HexproofFrom::NONE);
    counter(&mut g, it, CounterKind::HexproofFromBlack);
    let both = g.chars(it).hexproof_from;
    assert_eq!(both, HexproofFrom::MONOCOLORED.and(CounterKind::HexproofFromBlack.hexproof_from().expect("a hexproof from")));
    ban(&mut g, it);
    assert_eq!(g.chars(it).hexproof_from, HexproofFrom::NONE);
    turn_ends(&mut g);
    assert_eq!(g.chars(it).hexproof_from, both);
    for id in [it, stripped_first] {
        effect(&mut g, id, EffectKind::LoseAllAbilities, Duration::Indefinite);
    }
    counter(&mut g, stripped_first, CounterKind::HexproofFromMonocolored);
    assert_eq!((g.chars(it).hexproof_from, g.chars(stripped_first).hexproof_from), (HexproofFrom::NONE, HexproofFrom::MONOCOLORED));
}

/// The part of a resolving spell or ability's effect that would give it (CR 113.11): never had, though the effect would outlast the
/// ban, while its other part is. One that began before the ban is had again once that ends.
#[test]
fn an_effect_that_would_begin_meanwhile_never_gives_it() {
    let mut g = game();
    let [before, during, from] = [(); 3].map(|()| put(&mut g, &BEAR));
    let gift = EffectKind::AddKeywords(HEXPROOF.with(Keyword::Flying));
    effect(&mut g, before, gift, Duration::Indefinite);
    for id in [before, during, from] {
        ban(&mut g, id);
    }
    effect(&mut g, during, gift, Duration::Indefinite);
    effect(&mut g, during, EffectKind::AddKeywords(HEXPROOF), Duration::Indefinite);
    effect(&mut g, from, EffectKind::HexproofFrom(HexproofFrom::MONOCOLORED), Duration::Indefinite);
    for id in [before, during] {
        assert_eq!((has(&g, id, Keyword::Hexproof), has(&g, id, Keyword::Flying)), (false, true));
    }
    turn_ends(&mut g);
    assert_eq!((has(&g, before, Keyword::Hexproof), has(&g, before, Keyword::Flying)), (true, true));
    assert_eq!((has(&g, during, Keyword::Hexproof), has(&g, during, Keyword::Flying)), (false, true));
    assert_eq!(g.chars(from).hexproof_from, HexproofFrom::NONE);
    effect(&mut g, during, EffectKind::AddKeywords(HEXPROOF), Duration::Indefinite);
    assert!(has(&g, during, Keyword::Hexproof), "one that begins after the ban has ended is made whole");
}

/// CR 113.11, 707.9a: "becomes a copy of it, except it has hexproof and flying" (Lazav, Dimir Mastermind) begun meanwhile gives flying
/// alone, now and once the ban has ended, and a copy of the copy has no hexproof either; the same from an object that already has the
/// keyword by an exception of its own is copied, and had once the ban has ended. One begun before the ban, or after, is whole.
#[test]
fn a_copy_effect_that_would_begin_meanwhile_excepts_no_banned_keyword() {
    let mut g = game();
    let [before, during, copied, model] = [(); 4].map(|()| put(&mut g, &BEAR));
    let plain = cx(&mut g).copiable_values(model);
    let excepted = plain.with_keyword(Keyword::Hexproof).with_keyword(Keyword::Flying);
    let become_it = |g: &mut RulesGame, it, from, to| cantrip_api::Game::become_copy(&mut cx(g), it, it, from, to, Duration::Indefinite);
    become_it(&mut g, before, plain, excepted);
    for id in [before, during, copied] {
        ban(&mut g, id);
    }
    become_it(&mut g, during, plain, excepted);
    become_it(&mut g, copied, excepted, excepted);
    for id in [before, during, copied] {
        assert_eq!((has(&g, id, Keyword::Hexproof), has(&g, id, Keyword::Flying)), (false, true));
    }
    turn_ends(&mut g);
    assert_eq!([before, during, copied].map(|id| has(&g, id, Keyword::Hexproof)), [true, false, true]);
    assert!(has(&g, during, Keyword::Flying));
    let values = cx(&mut g).copiable_values(during);
    become_it(&mut g, model, values, values);
    assert_eq!((has(&g, model, Keyword::Hexproof), has(&g, model, Keyword::Flying)), (false, true));
    become_it(&mut g, during, plain, excepted);
    assert!(has(&g, during, Keyword::Hexproof), "one that begins after the ban has ended is made whole");
}

/// CR 613.8a: "creatures with hexproof have flying" depends on the effect that says a creature can't have it, so it applies after it
/// however old it is, and to none that can't.
#[test]
fn an_older_effect_that_reads_the_ability_waits_for_the_ban() {
    let mut g = game();
    let [it, other] = [(); 2].map(|()| put(&mut g, &BEAR));
    put(&mut g, &GIVER);
    put(&mut g, &READER);
    assert!(has(&g, it, Keyword::Flying));
    ban(&mut g, it);
    assert!(!has(&g, it, Keyword::Flying) && has(&g, other, Keyword::Flying));
}

/// CR 707.2, 613.2c: a copy effect gives it the copied creature's text in layer 1, and the ban takes hexproof from that in layer 6;
/// once the ban ends, the copy has what its copiable values say.
#[test]
fn a_copy_of_a_creature_with_it_has_it_once_the_ban_ends() {
    let mut g = game();
    let [it, model] = [&BEAR, &GUARDED].map(|card| put(&mut g, card));
    ban(&mut g, it);
    let values = cx(&mut g).copiable_values(model);
    cantrip_api::Game::become_copy(&mut cx(&mut g), it, it, values, values, Duration::Indefinite);
    assert_eq!((g.chars(it).name, has(&g, it, Keyword::Hexproof), has(&g, it, Keyword::Flying)), (GUARDED.name, false, true));
    turn_ends(&mut g);
    assert!(has(&g, it, Keyword::Hexproof));
}

/// CR 113.11 of a static ability (`StaticDef::cant_have`): what gives an opponent's creature flying - its text, a static ability from
/// before and from after, a counter, an effect that had begun - gives none while the archetype is there, and all of it does again once
/// it has gone. An ability that reads flying waits for it, however old (CR 613.8a), and its controller's creatures have theirs.
#[test]
fn a_static_ability_says_what_opponents_creatures_cant_have() {
    for giver in ["printed", "before", "after", "counter", "effect"] {
        let mut g = game();
        put(&mut g, &SPOTTER);
        let mine = put(&mut g, &BEAR);
        let it = put_theirs(&mut g, if giver == "printed" { &GUARDED } else { &BEAR });
        match giver {
            "before" => {
                put(&mut g, &WINGS);
            }
            "counter" => {
                let _ = crate::counters::put(&mut cx(&mut g), it, CounterKind::Flying, 1, YOU, crate::counters::How::Effect);
            }
            "effect" => effect(&mut g, it, EffectKind::AddKeywords(FLYING), Duration::Indefinite),
            _ => {}
        }
        let mark = g.state.mark();
        let archetype = put(&mut g, &ARCHETYPE);
        if giver == "after" {
            put(&mut g, &WINGS);
        }
        assert_eq!((has(&g, it, Keyword::Flying), has(&g, it, Keyword::Reach)), (false, false), "{giver}");
        assert!([mine, archetype].iter().all(|&id| has(&g, id, Keyword::Flying) && has(&g, id, Keyword::Reach)), "{giver}");
        effect(&mut g, archetype, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
        assert_eq!((has(&g, it, Keyword::Flying), has(&g, it, Keyword::Reach)), (true, true), "{giver}: the archetype has no abilities");
        turn_ends(&mut g);
        assert!(!has(&g, it, Keyword::Flying), "{giver}");
        g.state.revert(mark);
        assert_eq!(has(&g, it, Keyword::Flying), giver != "after", "{giver}: undone");
    }
}

/// An archetype on each side: every creature is an opponent's of one of them, so none has flying, whichever is older.
#[test]
fn two_archetypes_leave_no_creature_with_flying() {
    let mut g = game();
    let all = [put(&mut g, &BEAR), put(&mut g, &ARCHETYPE), put_theirs(&mut g, &ARCHETYPE), put_theirs(&mut g, &GUARDED)];
    assert!(all.iter().all(|&id| !has(&g, id, Keyword::Flying)));
}

/// CR 113.11: an effect of a spell or ability that would begin to give it flying meanwhile never does, though it would outlast the
/// archetype; its other part does, and so does the same effect on the archetype's own side.
#[test]
fn an_effect_that_would_begin_under_a_static_ban_never_gives_it() {
    let mut g = game();
    let archetype = put(&mut g, &ARCHETYPE);
    let (mine, it) = (put(&mut g, &BEAR), put_theirs(&mut g, &BEAR));
    for id in [mine, it] {
        effect(&mut g, id, EffectKind::AddKeywords(FLYING.with(Keyword::Reach)), Duration::Indefinite);
    }
    effect(&mut g, archetype, EffectKind::LoseAllAbilities, Duration::Indefinite);
    assert_eq!([mine, it].map(|id| (has(&g, id, Keyword::Flying), has(&g, id, Keyword::Reach))), [(true, true), (false, true)]);
    effect(&mut g, it, EffectKind::AddKeywords(FLYING), Duration::Indefinite);
    assert!(has(&g, it, Keyword::Flying), "one that begins once the ban has ended is made whole");
}
