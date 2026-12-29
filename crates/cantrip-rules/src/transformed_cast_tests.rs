//! A card cast transformed as an effect resolves (CR 608.2g, 712.8a) is judged as its back face alone, a "cast this spell
//! only ..." restriction of that face among it (CR 601.3), over test cards: no printed double-faced card in the engine has
//! a back face with such a restriction. So is one cast for its own disturb (CR 702.146a) or More Than Meets the Eye (CR 702.162a).

use crate::actions::{priority_options, stack_item};
use crate::cast::ways::could_cast_transformed_during_resolution;
use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);

/// "Cast this spell only if you have more than 10 life."
fn more_than_ten_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life > 10
}

/// The back face: no mana cost of its own (CR 712.8c-d), and a restriction on when it may be cast.
static BACK: CardDef = CardDef {
    name: "Transformed Cast Test Back",
    has_cost: false,
    types: TypeSet::of(&[CardType::Sorcery]),
    cast_only_if: Some(more_than_ten_life),
    ..CardDef::BLANK
};
static FRONT: CardDef = CardDef {
    name: "Transformed Cast Test Front",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    back: Some(&BACK),
    ..CardDef::BLANK
};
/// What resolves and would cast it.
static CASTER: CardDef = CardDef { name: "Transformed Cast Test Caster", types: TypeSet::of(&[CardType::Sorcery]), ..CardDef::BLANK };

/// Your precombat main phase: the double-faced card in your exile, and a spell of yours resolving on the stack.
fn game() -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FRONT, &BACK, &CASTER])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let card = game.state.push_obj(Obj::new(table.id_of(&FRONT), YOU, Zone::exile(YOU)));
    game.state.zone_push(Zone::exile(YOU), card);
    let caster = game.state.push_obj(Obj::new(table.id_of(&CASTER), YOU, Zone::STACK));
    game.state.zone_push(Zone::STACK, caster);
    let item = stack_item(StackKind::Spell, caster, AbilityRef { card: table.id_of(&CASTER), index: 0 }, YOU, &[]);
    game.state.stack_push(item);
    // It is resolving: its frame names it (`Cx::resolving`).
    let serial = game.state.stack.last().expect("the caster").serial;
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::Resolve { serial }));
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    (game, card)
}

fn cx(game: &mut Game) -> Cx<'_> {
    let frame = game.state.agenda.len() - 1;
    Cx { g: game, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

#[test]
fn a_back_face_cast_transformed_is_held_to_its_own_cast_only_restriction() {
    let (mut game, card) = game();
    assert!(could_cast_transformed_during_resolution(&mut cx(&mut game), card), "at 20 life the back face may be cast");
    game.state.update_player(YOU, |p| p.life = 5);
    assert!(!could_cast_transformed_during_resolution(&mut cx(&mut game), card), "at 5 life its restriction forbids the cast");
}

/// "Spells with mana value 3 or greater can't be cast" (as Gaddock Teeg's, for every spell).
fn below_three(q: &dyn Query, _: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    q.mana_value(spell) < 3
}
static WARDEN: CardDef = CardDef { name: "Transformed Cast Test Warden", types: TypeSet::of(&[CardType::Enchantment]), spell_rules: &[below_three], ..CardDef::BLANK };
/// The back face of a front face of mana value 4: a creature with no mana cost of its own.
static HEAVY_BACK: CardDef = CardDef {
    name: "Transformed Cast Test Colossus",
    has_cost: false,
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(6),
    toughness: Some(6),
    ..CardDef::BLANK
};
static HEAVY_FRONT: CardDef = CardDef {
    name: "Transformed Cast Test Squire",
    cost: ManaCost { generic: 4, ..ManaCost::ZERO },
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    back: Some(&HEAVY_BACK),
    ..CardDef::BLANK
};

/// The Squire in your exile, a spell of yours resolving, and the Warden on the battlefield if `warden`.
fn squire_game(warden: bool) -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&HEAVY_FRONT, &HEAVY_BACK, &WARDEN, &CASTER])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let card = game.state.push_obj(Obj::new(table.id_of(&HEAVY_FRONT), YOU, Zone::exile(YOU)));
    game.state.zone_push(Zone::exile(YOU), card);
    if warden {
        let warden = game.state.push_obj(Obj::new(table.id_of(&WARDEN), PlayerId(1), Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, warden);
    }
    let caster = game.state.push_obj(Obj::new(table.id_of(&CASTER), YOU, Zone::STACK));
    game.state.zone_push(Zone::STACK, caster);
    game.state.stack_push(stack_item(StackKind::Spell, caster, AbilityRef { card: table.id_of(&CASTER), index: 0 }, YOU, &[]));
    let serial = game.state.stack.last().expect("the caster").serial;
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::Resolve { serial }));
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    (game, card)
}

/// CR 601.3e, 712.6b, 202.3b: the card cast transformed is judged before the cast as the spell it would be - its back face,
/// with its front face's mana value, 4 - which the Warden forbids, so the cast is not offered at all and the card stays in exile.
#[test]
fn a_back_face_cast_transformed_is_judged_by_its_front_faces_mana_value_before_the_cast() {
    let (mut game, card) = squire_game(true);
    assert!(!could_cast_transformed_during_resolution(&mut cx(&mut game), card), "the cast is offered under the Warden");
    let cast = crate::cast::cast_transformed_during_resolution(&mut cx(&mut game), card).ok();
    assert_eq!(cast, Some(false), "the spell of mana value 4 was cast");
    assert!(game.state.obj(card).zone.is(ZoneKind::Exile), "the card left exile");
    assert_eq!(game.state.stack.len(), 1);
}

/// CR 712.6b, 601.2i: without the Warden it is cast, and its cast is recorded with its front face's mana value, 4, on the stack
/// too (CR 601.6: the check once its proposal is complete reads the same).
#[test]
fn a_back_face_cast_transformed_is_recorded_with_its_front_faces_mana_value() {
    let (mut game, card) = squire_game(false);
    assert_eq!(crate::cast::cast_transformed_during_resolution(&mut cx(&mut game), card).ok(), Some(true));
    let spell = game.state.stack.last().expect("the spell").object;
    assert_eq!(cantrip_api::Query::mana_value(&game, spell), 4);
    let recorded: Vec<u32> = game.log.iter().filter_map(|r| match r.event {
        Event::Cast(c) if c.spell == spell => Some(c.value(&game)),
        _ => None,
    }).collect();
    assert_eq!(recorded, [4]);
}

fn creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
}
/// A creature with an Aura for its back face (the disturb cards' shape).
static SPIRIT: CardDef = CardDef {
    name: "Transformed Cast Test Spirit",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    back: Some(&SHROUD),
    ..CardDef::BLANK
};
static SHROUD: CardDef = CardDef {
    name: "Transformed Cast Test Shroud",
    has_cost: false,
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    enchant: Some(target(creature)),
    ..CardDef::BLANK
};

/// The face that is up is what enters, an Aura here though the front face is none: the token a copy of a spell with that face up
/// becomes is attached to what the spell targeted (CR 707.10f-g, 608.3c).
#[test]
fn the_token_of_a_spell_copy_whose_back_face_is_an_aura_enters_attached() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&HEAVY_FRONT, &SPIRIT])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let mut put = |def: &'static CardDef, zone: Zone| {
        let id = game.state.push_obj(Obj::new(table.id_of(def), YOU, zone));
        game.state.zone_push(zone, id);
        id
    };
    let host = put(&HEAVY_FRONT, Zone::BATTLEFIELD);
    let spell = put(&SPIRIT, Zone::STACK);
    game.state.update_obj(spell, |o| o.transformed = true);
    game.state.stack_push(stack_item(StackKind::Spell, spell, AbilityRef { card: table.id_of(&SHROUD), index: u8::MAX }, YOU, &[Target::Object(host)]));
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::Priority));
    let cx = &mut cx(&mut game);
    let copy = crate::ops::copy_spell(cx, spell, YOU, false).ok().flatten().expect("the spell is copied");
    let at = cx.s().stack.iter().position(|i| i.object == copy).expect("the copy is on the stack");
    let item = cx.s().stack[at];
    crate::ops::resolve_copy_as_token(cx, &item, at).expect("the copy resolves");
    let token = *cx.s().battlefield().iter().find(|&&id| cx.s().obj(id).token).expect("the copy became a token");
    assert_eq!(cx.chars(token).name, SHROUD.name);
    assert_eq!(cx.s().obj(token).attached_to, Some(host));
}

/// CR 712.8a, 712.6a: judged as the spell it would be, its back face up, the card is put back as it was, its front face's alone.
#[test]
fn a_card_judged_as_cast_transformed_is_its_front_face_again() {
    let (mut game, card) = squire_game(false);
    assert!(could_cast_transformed_during_resolution(&mut cx(&mut game), card));
    let obj = game.state.obj(card);
    assert!(!obj.transformed && obj.copy.is_none());
    assert_eq!(cantrip_api::Query::chars(&game, card).name, HEAVY_FRONT.name);
}

/// CR 707.10g: a copy of a double-faced permanent spell cast transformed is one too, its back face up, with the mana value of the
/// front face it has (CR 202.3b, 712.6b), and the token it becomes is double-faced, its back face up (CR 712.10), and transforms.
/// Exceptions (CR 707.9b) are on both of its faces, as on both faces of a copy of that copy.
#[test]
fn a_copy_of_a_spell_cast_transformed_is_double_faced_and_so_is_its_token() {
    for (named, twice) in [(None, false), (Some("Copycat"), false), (Some("Copycat"), true)] {
        let (mut game, card) = squire_game(false);
        assert_eq!(crate::cast::cast_transformed_during_resolution(&mut cx(&mut game), card).ok(), Some(true));
        let spell = game.state.stack.last().expect("the spell").object;
        let cx = &mut cx(&mut game);
        let values = cantrip_api::Query::copiable_values(cx, spell);
        assert_eq!((values.faces(), values.back_up()), (Some(cx.cards().id_of(&HEAVY_FRONT)), true));
        let mut copy = match named {
            Some(name) => crate::ops::copy_spell_as(cx, spell, YOU, false, Some(values.named(name))),
            None => crate::ops::copy_spell(cx, spell, YOU, false),
        }.ok().flatten().expect("the spell is copied");
        if twice {
            copy = crate::ops::copy_spell(cx, copy, YOU, false).ok().flatten().expect("the copy is copied");
            let again = cantrip_api::Query::copiable_values(cx, copy);
            copy = crate::ops::copy_spell_as(cx, copy, YOU, false, Some(again)).ok().flatten().expect("and again");
        }
        let name = |face: &CardDef| named.unwrap_or(face.name);
        assert_eq!((cx.chars(copy).name, cx.chars(copy).power), (name(&HEAVY_BACK), Some(6)));
        assert_eq!(cantrip_api::Query::mana_value(cx, copy), 4);
        let at = cx.s().stack.iter().position(|i| i.object == copy).expect("the copy is on the stack");
        let item = cx.s().stack[at];
        crate::ops::resolve_copy_as_token(cx, &item, at).expect("the copy resolves");
        let token = *cx.s().battlefield().iter().find(|&&id| cx.s().obj(id).token).expect("the copy became a token");
        assert!(cantrip_api::Query::double_faced(cx, token) && cx.s().obj(token).transformed);
        assert_eq!((cx.chars(token).name, cx.chars(token).power), (name(&HEAVY_BACK), Some(6)));
        assert!(crate::ops::turn_over(cx, token).expect("nothing is asked"));
        assert_eq!((cx.chars(token).name, cx.chars(token).power), (name(&HEAVY_FRONT), Some(1)));
    }
}

/// The cards cast transformed for their own disturb cost, {0} here (CR 702.146a): a creature with a creature behind it, one with
/// an instant that may be cast only at more than 10 life, one with an Aura. "Exile it instead" is on the Aura alone.
static DISTURB: &[WayDef] = &[cantrip_api::way(Cost::mana(ManaCost::ZERO), ZoneKind::Graveyard, "Disturb {0}").kind(WayKind::Disturb)];
static HAUNTED: CardDef = CardDef { name: "Disturb Test Squire", ways: DISTURB, ..HEAVY_FRONT };
static QUICK_BACK: CardDef = CardDef { name: "Disturb Test Flicker", types: TypeSet::of(&[CardType::Instant]), ..BACK };
static QUICK: CardDef = CardDef { name: "Disturb Test Wisp", ways: DISTURB, back: Some(&QUICK_BACK), ..FRONT };
static SHROUDED: CardDef = CardDef { name: "Disturb Test Spirit", ways: DISTURB, ..SPIRIT };

/// Your card `def` in `zone`, you with priority in `active`'s precombat main phase, and `others` on the battlefield, theirs.
fn disturb_game(def: &'static CardDef, zone: Zone, active: PlayerId, others: &[&'static CardDef]) -> (Game, ObjectId) {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&HAUNTED, &HEAVY_BACK, &QUICK, &QUICK_BACK, &SHROUDED, &SHROUD, &WARDEN, &FRONT, &BACK])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let mut put = |def: &'static CardDef, owner: PlayerId, zone: Zone| {
        let id = game.state.push_obj(Obj::new(table.id_of(def), owner, zone));
        game.state.zone_push(zone, id);
        id
    };
    let card = put(def, YOU, zone);
    for def in others {
        put(def, PlayerId(1), Zone::BATTLEFIELD);
    }
    game.state.update_turn(|t| {
        t.active = active;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::Priority));
    (game, card)
}

/// Whether the cast for its disturb cost is offered with priority.
fn disturb_offered(game: &mut Game, card: ObjectId) -> bool {
    priority_options(&mut cx(game), YOU).iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(card) && o.index == 1)
}

/// CR 702.146a: "from your graveyard", and nowhere else; the graveyard offers no other way to cast it.
#[test]
fn disturb_casts_from_the_graveyard_alone() {
    let (mut game, card) = disturb_game(&HAUNTED, Zone::graveyard(YOU), YOU, &[]);
    let offered: Vec<u8> = priority_options(&mut cx(&mut game), YOU).iter().filter(|o| o.source == Some(card)).map(|o| o.index).collect();
    assert_eq!(offered, [1]);
    for zone in [Zone::hand(YOU), Zone::exile(YOU)] {
        let (mut game, card) = disturb_game(&HAUNTED, zone, YOU, &[]);
        assert!(!disturb_offered(&mut game, card), "{zone:?}");
    }
}

/// CR 712.8c, 601.3: only the back face says when it may be cast: an instant there is cast on another player's turn though the
/// front face is a creature, a creature or an Aura is not, and the back face's "cast only if" holds.
#[test]
fn a_disturb_cast_has_its_back_faces_timing_and_restrictions() {
    let theirs = PlayerId(1);
    let (mut game, card) = disturb_game(&QUICK, Zone::graveyard(YOU), theirs, &[]);
    assert!(disturb_offered(&mut game, card));
    game.state.update_player(YOU, |p| p.life = 5);
    assert!(!disturb_offered(&mut game, card), "its restriction does not hold");
    for def in [&HAUNTED, &SHROUDED] {
        let (mut game, card) = disturb_game(def, Zone::graveyard(YOU), theirs, &[&FRONT]);
        assert!(!disturb_offered(&mut game, card), "{} at instant speed", def.name);
        let (mut game, card) = disturb_game(def, Zone::graveyard(YOU), YOU, &[&FRONT]);
        assert!(disturb_offered(&mut game, card), "{} at sorcery speed", def.name);
    }
}

/// CR 303.4a, 601.2c: an Aura back face targets as it is cast, so with nothing to enchant it is not offered.
#[test]
fn a_disturbed_aura_needs_something_to_enchant() {
    let (mut game, card) = disturb_game(&SHROUDED, Zone::graveyard(YOU), YOU, &[]);
    assert!(!disturb_offered(&mut game, card));
}

/// CR 712.6b, 202.3b, 601.3e: a ban on mana value 3 or greater reads the front face's 4, not the back's none.
#[test]
fn a_disturb_cast_is_judged_by_its_front_faces_mana_value() {
    let (mut game, card) = disturb_game(&HAUNTED, Zone::graveyard(YOU), YOU, &[&WARDEN]);
    assert!(!disturb_offered(&mut game, card));
}

/// CR 712.6b, 702.146b: on the stack the spell is its back face with the front face's mana value.
#[test]
fn a_disturbed_spell_is_its_back_face_on_the_stack() {
    let (mut game, card) = disturb_game(&HAUNTED, Zone::graveyard(YOU), YOU, &[]);
    let cx_ = &mut cx(&mut game);
    let (terms, by) = crate::cast::ways::Way::named(&*cx_, cx_.cards(), YOU, card, 1, None, None).expect("the disturb").made_by(&*cx_, cx_.cards(), YOU);
    assert!(crate::cast::cast(cx_, YOU, card, 1, &[], terms, by, false).is_ok(), "nothing is asked");
    let spell = game.state.stack.last().expect("the spell").object;
    assert!(game.state.obj(spell).transformed);
    let q: &dyn Query = &game;
    assert_eq!((q.chars(spell).name, q.chars(spell).power, q.mana_value(spell)), (HEAVY_BACK.name, Some(6), 4));
}

/// The cards cast converted for their own More Than Meets the Eye cost, {0} here (CR 702.162a): a creature of mana value 4 with an
/// artifact that is no creature behind it, and one whose back face may be cast only at more than 10 life.
static MEETS_THE_EYE: &[WayDef] = &[cantrip_api::way(Cost::mana(ManaCost::ZERO), ZoneKind::Hand, "More Than Meets the Eye {0}").kind(WayKind::MoreThanMeetsTheEye)];
static CAR: CardDef = CardDef { name: "Converted Cast Test Car", has_cost: false, types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
static ROBOT: CardDef = CardDef { name: "Converted Cast Test Robot", ways: MEETS_THE_EYE, back: Some(&CAR), ..HEAVY_FRONT };
static LIMITED: CardDef = CardDef { name: "Converted Cast Test Racer", ways: MEETS_THE_EYE, ..FRONT };

fn creature_spell(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    q.chars(card).is(CardType::Creature)
}
fn noncreature_spell(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    !q.chars(card).is(CardType::Creature)
}
/// "You may cast creature spells from the top of your library" and "you may cast noncreature spells" from there.
static CREATURES: CardDef = CardDef { name: "Converted Cast Test Horde", types: TypeSet::of(&[CardType::Enchantment]), play_rules: &[PlayRule::LibraryTopSpells(creature_spell, None)], ..CardDef::BLANK };
static NONCREATURES: CardDef = CardDef { name: "Converted Cast Test Library", types: TypeSet::of(&[CardType::Enchantment]), play_rules: &[PlayRule::LibraryTopSpells(noncreature_spell, None)], ..CardDef::BLANK };

/// Your card `def` in `zone` in your main phase, with `other` on the battlefield under `whose` control.
fn convert_game(def: &'static CardDef, zone: Zone, other: Option<(&'static CardDef, PlayerId)>) -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&ROBOT, &CAR, &LIMITED, &BACK, &WARDEN, &CREATURES, &NONCREATURES])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let mut put = |def: &'static CardDef, owner: PlayerId, zone: Zone| {
        let id = game.state.push_obj(Obj::new(table.id_of(def), owner, zone));
        game.state.zone_push(zone, id);
        id
    };
    let card = put(def, YOU, zone);
    if let Some((def, whose)) = other {
        put(def, whose, Zone::BATTLEFIELD);
    }
    game.state.see_statics();
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    game.state.add_mana(YOU, Mana::C, 4, card, None, Default::default(), false);
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::Priority));
    (game, card)
}

/// The ways `card` is offered to be cast with priority: 0 for its mana cost, 1 converted.
fn casts_offered(game: &mut Game, card: ObjectId) -> Vec<u8> {
    let mut ways: Vec<u8> =
        priority_options(&mut cx(game), YOU).iter().filter(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)).map(|o| o.index).collect();
    ways.sort_unstable();
    ways
}

/// CR 702.162a: an alternative cost, from the hand and not by itself from another zone, which it gives no permission to cast from.
#[test]
fn more_than_meets_the_eye_is_a_cost_and_no_permission() {
    let (mut game, card) = convert_game(&ROBOT, Zone::hand(YOU), None);
    assert_eq!(casts_offered(&mut game, card), [0, 1]);
    for zone in [Zone::graveyard(YOU), Zone::exile(YOU), Zone::library(YOU)] {
        let (mut game, card) = convert_game(&ROBOT, zone, None);
        assert_eq!(casts_offered(&mut game, card), [], "{zone:?}");
    }
}

/// CR 712.8c, 601.3e: a permission to cast creature spells casts the creature the front face is and not the artifact behind it; one to
/// cast noncreature spells casts the card converted alone.
#[test]
fn a_permission_is_judged_by_the_back_face_of_a_card_cast_converted() {
    let (mut game, card) = convert_game(&ROBOT, Zone::library(YOU), Some((&CREATURES, YOU)));
    assert_eq!(casts_offered(&mut game, card), [0]);
    let (mut game, card) = convert_game(&ROBOT, Zone::library(YOU), Some((&NONCREATURES, YOU)));
    assert_eq!(casts_offered(&mut game, card), [1]);
}

/// CR 712.8c-d, 202.3b: the back face's restriction holds for the card cast converted alone, and a ban on mana value 3 or greater reads
/// the front face's 4 for both.
#[test]
fn a_converted_cast_is_judged_by_its_back_face_with_the_front_faces_mana_value() {
    let (mut game, card) = convert_game(&LIMITED, Zone::hand(YOU), None);
    assert_eq!(casts_offered(&mut game, card), [0, 1]);
    game.state.update_player(YOU, |p| p.life = 5);
    assert_eq!(casts_offered(&mut game, card), [0]);
    let (mut game, card) = convert_game(&ROBOT, Zone::hand(YOU), Some((&WARDEN, PlayerId(1))));
    assert_eq!(casts_offered(&mut game, card), []);
}

/// CR 712.8a, 202.3b: on the stack the spell is its back face, with the front face's mana value.
#[test]
fn a_spell_cast_converted_is_its_back_face_on_the_stack() {
    let (mut game, card) = convert_game(&ROBOT, Zone::hand(YOU), None);
    let cx_ = &mut cx(&mut game);
    let (terms, by) = crate::cast::ways::Way::named(&*cx_, cx_.cards(), YOU, card, 1, None, None).expect("the way").made_by(&*cx_, cx_.cards(), YOU);
    assert!(crate::cast::cast(cx_, YOU, card, 1, &[], terms, by, false).is_ok(), "nothing is asked");
    let spell = game.state.stack.last().expect("the spell").object;
    assert!(game.state.obj(spell).transformed);
    let q: &dyn Query = &game;
    assert_eq!((q.chars(spell).name, q.chars(spell).types, q.mana_value(spell)), (CAR.name, CAR.types, 4));
}
