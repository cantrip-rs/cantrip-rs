//! What the halves of a fused split spell (CR 702.102d) make by a place in their own card's lists - a delayed triggered
//! ability, a replacement effect for the turn - as each half's instructions are followed: each half's own, not the whole
//! split card's, which lists none.

use crate::{Cx, Game, Setup, ops, resolve};
use cantrip_api::*;
use cantrip_mechanics::replacements::{EXILE_INSTEAD_OF_DYING, exile_if_it_would_die};
use cantrip_state::{Frame, FrameKind, WAY_FUSED};

const YOU: PlayerId = PlayerId(0);

static CREATURE: CardDef =
    CardDef { name: "Fused Test Creature", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

const INSTANT: CardDef = CardDef { has_cost: true, types: TypeSet::of(&[CardType::Instant]), ..CardDef::BLANK };

/// "When a creature enters this turn, ..." with nothing to do, for its text's card alone to be read.
const LATER: AbilityDef = AbilityDef::Triggered(TriggeredDef { text: "Later", ..TriggeredDef::BLANK });

fn make_later(g: &mut dyn cantrip_api::Game, item: &StackItem) {
    g.delayed_trigger(DelayedWhen::WhenEvent, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
}

fn left(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    for creature in g.state().battlefield().to_vec() {
        exile_if_it_would_die(g, item, 0, creature);
    }
    make_later(g, item);
    Ok(())
}

fn right(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    make_later(g, item);
    Ok(())
}

static LEFT: CardDef =
    CardDef { name: "Fused Test Left", spell: spell(&[], left), delayed: &[LATER], granted_replacements: &[EXILE_INSTEAD_OF_DYING], ..INSTANT };
static RIGHT: CardDef = CardDef { name: "Fused Test Right", spell: spell(&[], right), delayed: &[LATER], ..INSTANT };
static FUSED: CardDef = CardDef { name: "Fused Test Left // Right", split: Some((&LEFT, &RIGHT)), fuse: true, ..INSTANT };

fn put(g: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, zone));
    g.state.zone_push(zone, id);
    id
}

#[test]
fn a_fused_half_makes_what_its_own_card_lists() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&CREATURE, &LEFT, &RIGHT, &FUSED])));
    let deck = || vec![table.id_of(&CREATURE); 5];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    let creature = put(&mut g, &CREATURE, Zone::BATTLEFIELD);
    let spell = put(&mut g, &FUSED, Zone::STACK);
    let mut item = crate::actions::stack_item(StackKind::Spell, spell, AbilityRef::spell(table.id_of(&FUSED)), YOU, &[]);
    item.way = WAY_FUSED;
    g.state.stack_push(item);
    let serial = g.state.stack.last().expect("the spell").serial;
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    let frame = g.state.agenda.len() - 1;
    let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    resolve::resolve(&mut cx).expect("nothing is asked");
    let made: Vec<CardId> = cx.s().delayed.iter().map(|d| d.ability.card).collect();
    assert_eq!(made, [table.id_of(&LEFT), table.id_of(&RIGHT)]);
    // The left half's replacement effect is found among its own as the creature would die.
    ops::destroy_together(&mut cx, &[creature], ZoneReason::Destroy);
    let gone = cx.s().obj(creature).became.expect("it left the battlefield");
    assert!(cx.s().obj(gone).zone.is(ZoneKind::Exile));
}
