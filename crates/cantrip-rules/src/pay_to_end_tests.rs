//! "This creature loses this ability and becomes an Aura enchantment with enchant creature. ... You may pay [cost] to end this
//! effect" (the Licids): the loss of one ability (`EffectKind::LoseAbility`, CR 113.10b, 613.1f) and the special action that
//! ends a whole effect (`EffectKind::PayToEnd`, CR 116.2c), over a test card of their shape.

use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static FILLER: CardDef = CardDef { name: "Pay To End Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

fn a_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
}

/// A 1/1 Licid that has another ability after the one it loses.
static LICID: CardDef = CardDef {
    name: "Pay To End Licid",
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Licid]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[ability(TAP, nothing, "{T}: Become an Aura."), ability(TAP, nothing, "{T}: Another ability.")],
    delayed: &[ability(cost("{0}"), nothing, "You may pay {0} to end this effect.").special_action()],
    becomes_aura_enchant: Some(target(a_creature)),
    ..CardDef::BLANK
};

static BEAR: CardDef = CardDef { name: "Pay To End Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

fn game() -> Game {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &LICID, &BEAR])));
    let deck = || vec![cards.id_of(&FILLER); 20];
    Game::new(cards, &Setup { decks: vec![deck(), deck()], ..Default::default() })
}

fn put(g: &mut Game, def: &'static CardDef) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, Zone::BATTLEFIELD));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| o.timestamp = timestamp);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: vec![], damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn become_aura(g: &mut Game, licid: ObjectId, host: ObjectId) {
    let card = g.cards.id_of(&LICID);
    let mut c = cx(g);
    instruction(&mut c, |g| {
        for kind in [
            EffectKind::SetTypes(TypeSet::of(&[CardType::Enchantment])),
            EffectKind::AddSubtype(Subtype::Aura),
            EffectKind::LoseAbility(AbilityRef { card, index: 0 }),
            EffectKind::Enchant(card),
            EffectKind::PayToEnd(AbilityRef::delayed(card, 0)),
        ] {
            g.add_effect(licid, licid, kind, Duration::Indefinite);
        }
    });
    cantrip_api::Game::end_sentence(&mut c);
    cantrip_api::Game::attach(&mut c, licid, host);
}

fn abilities(g: &mut Game, id: ObjectId) -> Vec<AbilityRef> {
    cx(g).chars(id).abilities().collect()
}

/// Only the ability named is lost, the one after it kept, and paying ends every part of the effect: the permanent is the
/// creature it was, with the ability, and the state-based actions unattach it and leave it on the battlefield (CR 704.5p).
#[test]
fn paying_ends_every_part_of_the_effect() {
    let mut g = game();
    let (licid, bear) = (put(&mut g, &LICID), put(&mut g, &BEAR));
    let card = g.cards.id_of(&LICID);
    let (first, other) = (AbilityRef { card, index: 0 }, AbilityRef { card, index: 1 });
    become_aura(&mut g, licid, bear);
    assert_eq!(abilities(&mut g, licid), [other, AbilityRef::enchant_given(card)]);
    let chars = cx(&mut g).chars(licid).clone();
    assert!(chars.is(CardType::Enchantment) && !chars.is(CardType::Creature) && chars.has_subtype(Subtype::Aura) && !chars.has_subtype(Subtype::Licid));
    assert!(!crate::settle::state_based_actions_alone(&mut cx(&mut g)).unwrap_or(true), "a legal Aura stays");
    assert_eq!(g.state.obj(licid).attached_to, Some(bear));

    assert!(crate::special::granted_special_actions(&g.state, THEM).next().is_none(), "the effect's controller alone may pay");
    let offered: Vec<Target> = crate::special::granted_special_actions(&g.state, YOU).map(|a| a.about).collect();
    assert!(offered == [Target::Object(bear)], "told by what it enchants");
    assert!(crate::special::player_special_action(&mut cx(&mut g), YOU, 0).is_ok());
    assert!(g.state.effects.is_empty(), "every part of it");
    assert_eq!(abilities(&mut g, licid), [first, other]);
    assert!(cx(&mut g).chars(licid).is(CardType::Creature));
    assert!(crate::settle::state_based_actions_alone(&mut cx(&mut g)).unwrap_or(false));
    assert_eq!(g.state.obj(licid).attached_to, None);
    assert!(g.state.battlefield().contains(&licid));
}

/// Two activations are two effects, each paid for alone (CR 611.2, 116.2c): after one payment the other still makes it an Aura.
#[test]
fn each_effect_is_ended_by_its_own_payment() {
    let mut g = game();
    let (licid, bear) = (put(&mut g, &LICID), put(&mut g, &BEAR));
    become_aura(&mut g, licid, bear);
    become_aura(&mut g, licid, bear);
    assert_eq!(crate::special::granted_special_actions(&g.state, YOU).count(), 2);
    assert_eq!(g.state.effects.len(), 10);
    assert!(crate::special::player_special_action(&mut cx(&mut g), YOU, 1).is_ok());
    assert_eq!(g.state.effects.len(), 5);
    assert!(!cx(&mut g).chars(licid).is(CardType::Creature));
    assert!(crate::special::player_special_action(&mut cx(&mut g), YOU, 0).is_ok());
    assert!(g.state.effects.is_empty() && cx(&mut g).chars(licid).is(CardType::Creature));
}

/// The loss is at its timestamp (CR 613.7b): every instance had by then goes (CR 113.10b), one given later is kept.
#[test]
fn an_ability_given_after_the_loss_is_kept() {
    let mut g = game();
    let licid = put(&mut g, &LICID);
    let card = g.cards.id_of(&LICID);
    let (lost, other) = (AbilityRef { card, index: 0 }, AbilityRef { card, index: 1 });
    let mut c = cx(&mut g);
    cantrip_api::Game::add_effect(&mut c, licid, licid, EffectKind::AddAbility(lost), Duration::Indefinite);
    cantrip_api::Game::add_effect(&mut c, licid, licid, EffectKind::LoseAbility(lost), Duration::Indefinite);
    assert_eq!(abilities(&mut g, licid), [other], "the printed one and the one given before");
    cantrip_api::Game::add_effect(&mut cx(&mut g), licid, licid, EffectKind::AddAbility(lost), Duration::Indefinite);
    assert_eq!(abilities(&mut g, licid), [other, lost]);
}

/// The way to end it goes with the permanent it is about (CR 400.7): a Licid that left the battlefield offers nothing.
#[test]
fn it_is_offered_no_more_once_the_permanent_is_gone() {
    let mut g = game();
    let (licid, bear) = (put(&mut g, &LICID), put(&mut g, &BEAR));
    become_aura(&mut g, licid, bear);
    cantrip_api::Game::move_to(&mut cx(&mut g), licid, Zone::graveyard(YOU));
    assert!(crate::special::granted_special_actions(&g.state, YOU).next().is_none());
}
