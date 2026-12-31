//! An Equipment attached to a permanent "as though [it] were a creature" (CR 702.6e; `ops::attach_as_though_to_a_creature`): the
//! exception is that attachment's alone, and whether the Equipment stays is judged as ever (CR 301.5c, 704.5n).

use crate::{Cx, Game, Setup, ops};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

fn attached(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    view.state().obj(source).attached_to == Some(affected)
}
fn a_creature(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.types = chars.types.with(CardType::Creature);
}
fn itself(_: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected
}
fn protection_from_red(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protection = chars.protection.with(Color::Red);
}
/// A bonus, so that the 0/0 it makes lives.
fn plus_two(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.toughness = chars.toughness.map(|t| t + 2);
}

static PLAIN: CardDef = CardDef {
    name: "As Though Equipment",
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Equipment]),
    colors: Some(ColorSet::of(Color::Red)),
    ..CardDef::BLANK
};
static ANIMATING: CardDef = CardDef {
    name: "As Though Animating Equipment",
    statics: &[
        static_ability(Layer::Type, attached, a_creature, "Equipped permanent is a creature in addition to its other types."),
        static_ability(Layer::PtModify, attached, plus_two, "Equipped creature gets +0/+2."),
    ],
    ..PLAIN
};
static LIVING_EQUIPMENT: CardDef = CardDef { name: "As Though Living Equipment", types: TypeSet::of(&[CardType::Artifact, CardType::Creature]), power: Some(1), toughness: Some(1), ..ANIMATING };
static ROCK: CardDef = CardDef { name: "As Though Rock", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
static WARDED_ROCK: CardDef =
    CardDef { name: "As Though Warded Rock", statics: &[static_ability(Layer::Ability, itself, protection_from_red, "Protection from red")], ..ROCK };

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PLAIN, &ANIMATING, &LIVING_EQUIPMENT, &ROCK, &WARDED_ROCK])));
    Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() })
}

fn put(game: &mut Game, def: &'static CardDef) -> ObjectId {
    let mut obj = Obj::new(game.cards.id_of(def), PlayerId(0), Zone::BATTLEFIELD);
    obj.timestamp = game.state.timestamp();
    let id = game.state.push_obj(obj);
    game.state.zone_push(Zone::BATTLEFIELD, id);
    game.state.see_statics();
    id
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// The state-based actions performed in a settling frame of the game's own, as the rules perform them.
fn state_based_actions(g: &mut Game) {
    g.state.frame_push(Frame::new(FrameKind::Settle));
    let frame = g.state.agenda.len() - 1;
    crate::settle::state_based_actions_alone(&mut Cx { frame, ..cx(g) }).expect("nothing is asked");
}

#[test]
fn one_that_makes_it_a_creature_stays_and_no_other_attachment_of_it_is_allowed() {
    let mut g = game();
    let (equipment, rock, other) = (put(&mut g, &ANIMATING), put(&mut g, &ROCK), put(&mut g, &ROCK));
    assert!(!ops::attach(&mut cx(&mut g), equipment, rock), "an Equipment is attached to a creature only (CR 301.5)");
    assert!(ops::attach_as_though_to_a_creature(&mut cx(&mut g), equipment, rock));
    state_based_actions(&mut g);
    assert_eq!(g.state.obj(equipment).attached_to, Some(rock), "it is a creature now (CR 704.5n)");
    // The exception was that attachment's: neither the Equipment nor what it is on carries it.
    assert!(!ops::attach(&mut cx(&mut g), equipment, other));
    assert_eq!(g.state.obj(equipment).attached_to, Some(rock), "an attachment that can't be made moves nothing (CR 701.3b)");
}

#[test]
fn one_whose_host_is_still_no_creature_becomes_unattached() {
    let mut g = game();
    let (equipment, rock) = (put(&mut g, &PLAIN), put(&mut g, &ROCK));
    assert!(ops::attach_as_though_to_a_creature(&mut cx(&mut g), equipment, rock));
    state_based_actions(&mut g);
    assert_eq!(g.state.obj(equipment).attached_to, None, "CR 301.5c, 704.5n");
}

#[test]
fn nothing_else_of_what_may_be_attached_is_waived() {
    let mut g = game();
    let (equipment, living, rock, warded) = (put(&mut g, &ANIMATING), put(&mut g, &LIVING_EQUIPMENT), put(&mut g, &ROCK), put(&mut g, &WARDED_ROCK));
    assert!(!ops::attach_as_though_to_a_creature(&mut cx(&mut g), equipment, warded), "protection from red (CR 702.16d)");
    assert!(!ops::attach_as_though_to_a_creature(&mut cx(&mut g), living, rock), "an Equipment that's a creature (CR 301.5c)");
    assert!(!ops::attach_as_though_to_a_creature(&mut cx(&mut g), equipment, equipment), "itself (CR 301.5c)");
}
