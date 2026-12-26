//! A cost change a card states of one of its ways alone (`WayDef::cost_change`, CR 601.2f): "Flashback {4}{U}. This spell
//! costs {2} less to cast this way."

use crate::advice::{cast_total, looks_payable, Advice};
use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::flashback;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn two_less(_: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(2)
}

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

/// A {3}{U} sorcery with "Flashback {4}{U}. This spell costs {2} less to cast this way."
static LESS_THIS_WAY: CardDef = CardDef {
    name: "Way Cost Probe",
    cost: mana("{3}{U}"),
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    ways: &[flashback::way(cost("{4}{U}"), "Flashback {4}{U}").cost_change(two_less)],
    spell: spell(&[], nothing),
    ..CardDef::BLANK
};

static FILLER: CardDef = CardDef { name: "Way Cost Filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// `YOU` with priority in the first main phase, the probe in `zone` and `blue` and `colorless` mana in the pool.
fn setup(zone: Zone, blue: u32, colorless: u32) -> (Game, ObjectId) {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&LESS_THIS_WAY, &FILLER])));
    let deck = vec![cards.id_of(&FILLER); 20];
    let mut g = Game::new(cards, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    g.verify = true;
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.number = 1;
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.update_player(YOU, |p| p.turn_began = 1);
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let mut put = |def: &'static CardDef, zone: Zone| {
        let id = g.state.push_obj(Obj::new(cards.id_of(def), YOU, zone));
        g.state.zone_push(zone, id);
        id
    };
    let (land, probe) = (put(&FILLER, Zone::BATTLEFIELD), put(&LESS_THIS_WAY, zone));
    g.state.see_statics();
    g.state.add_mana(YOU, Mana::U, blue, land, None, ManaLasts::Step, false);
    g.state.add_mana(YOU, Mana::C, colorless, land, None, ManaLasts::Step, false);
    g.run();
    (g, probe)
}

fn cast_of(g: &Game, probe: ObjectId) -> ActionOption {
    match &g.pending().expect("priority").kind {
        RequestKind::Priority { options } => options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(probe)).cloned().expect("the cast is offered"),
        other => panic!("{other:?}"),
    }
}

/// CR 601.2f: from the graveyard, by its flashback, {4}{U} costs {2} less - in the menu row's total, in what looks payable, and
/// in what the cast takes from the pool.
#[test]
fn a_ways_own_reduction_applies_to_a_cast_that_way() {
    let (mut g, probe) = setup(Zone::graveyard(YOU), 1, 2);
    let option = cast_of(&g, probe);
    assert_eq!(cast_total(&Advice::new(&g), YOU, &option), Some((mana("{4}{U}"), mana("{2}{U}"), 0)));
    assert!(looks_payable(&Advice::new(&g), YOU, &option));
    assert_eq!(g.state.judged_way.get(), None, "set only for the length of the judgment");
    let request = g.pending().cloned().unwrap();
    g.answer(request.id, YOU, Answer::Act(Action::of(&option))).unwrap();
    g.run();
    while let Some(RequestKind::PayCosts { options, .. }) = g.pending().map(|r| r.kind.clone()) {
        let next = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).or_else(|| options.iter().find(|o| o.kind == ActionKind::AssignMana)).expect("the pool pays the total");
        let request = g.pending().cloned().unwrap();
        g.answer(request.id, YOU, Answer::Act(Action::of(next))).unwrap();
        g.run();
    }
    assert_eq!(g.state.stack.len(), 1, "the spell was cast");
    assert_eq!(g.state.player(YOU).pool.total(), 0, "for {{2}}{{U}}");
}

/// One mana short of the reduced total, it does not look payable.
#[test]
fn a_ways_own_reduction_is_no_more_than_it_says() {
    let (g, probe) = setup(Zone::graveyard(YOU), 1, 1);
    assert!(!looks_payable(&Advice::new(&g), YOU, &cast_of(&g, probe)));
}

/// Cast from the hand for its mana cost, it costs that: the reduction is of the other way (CR 118.9, 601.2f).
#[test]
fn a_ways_own_reduction_does_not_apply_to_another_cast() {
    let (g, probe) = setup(Zone::hand(YOU), 1, 2);
    let option = cast_of(&g, probe);
    assert_eq!(cast_total(&Advice::new(&g), YOU, &option), Some((mana("{3}{U}"), mana("{3}{U}"), 0)));
    assert!(!looks_payable(&Advice::new(&g), YOU, &option), "{{3}}{{U}} takes a fourth mana");
}
