//! "Hexproof from activated and triggered abilities" (Volatile Stormdrake; `HexproofFrom::ABILITIES`): no activated or
//! triggered ability an opponent controls can target the permanent, whatever its source (CR 702.11d); its controller's abilities
//! can, and so can any spell.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static WARDED: CardDef = CardDef {
    name: "Hexproof From Abilities Test Warded",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    hexproof_from: HexproofFrom::ABILITIES,
    ..CardDef::BLANK
};
/// A colorless artifact with an activated and a triggered ability that target a creature.
static SOURCE: CardDef = CardDef {
    name: "Hexproof From Abilities Test Source",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        ability(cost("{T}"), nothing, "{T}: Target creature.").targets(&[targets::CREATURE]),
        triggered(triggers::THIS_ENTERS, nothing, "When this artifact enters, target creature.").targets(&[targets::CREATURE]),
    ],
    ..CardDef::BLANK
};
static SPELL: CardDef = CardDef { name: "Hexproof From Abilities Test Spell", types: TypeSet::of(&[CardType::Instant]), spell: spell(&[targets::CREATURE], nothing), ..CardDef::BLANK };
static FILLER: CardDef = CardDef { name: "Hexproof From Abilities Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn permanent(g: &mut Game, def: &'static CardDef, controller: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), controller, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

/// Each ability of an opponent's source is stopped, the controller's own are not.
#[test]
fn only_an_opponents_abilities_cant_target_it() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&WARDED, &SOURCE, &SPELL, &FILLER])));
    let deck = vec![table.id_of(&FILLER); 30];
    let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    let warded = permanent(&mut g, &WARDED, P0);
    let (mine, theirs) = (permanent(&mut g, &SOURCE, P0), permanent(&mut g, &SOURCE, P1));
    let can = |source, controller, index| crate::layers::can_target(g.cards, &g.state, &g.log, &g.ability_asker(source, controller, index), Target::Object(warded));
    for index in [0, 1] {
        assert!(!can(theirs, P1, index), "ability {index} of the opponent's source");
        assert!(can(mine, P0, index), "ability {index} of the controller's source");
    }
}

/// An opponent's spell can be cast targeting it.
#[test]
fn an_opponents_spell_can_target_it() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&WARDED, &SOURCE, &SPELL, &FILLER])));
    let mut deck = vec![table.id_of(&SPELL)];
    deck.extend(std::iter::repeat_n(table.id_of(&FILLER), 30));
    let mut g = Game::new(table, &Setup { decks: vec![deck, vec![table.id_of(&FILLER); 30]], ..Default::default() });
    let warded = permanent(&mut g, &WARDED, P1);
    for _ in 0..50 {
        g.run();
        let ask = g.pending().cloned().expect("a question");
        let RequestKind::Priority { options } = &ask.kind else { panic!("unexpected question {:?}", ask.kind) };
        if let Some(o) = options.iter().find(|o| o.kind == ActionKind::CastSpell && ask.player == P0) {
            assert_eq!(o.target_candidates, vec![Target::Object(warded)]);
            let mut action = Action::of(o);
            action.targets = vec![Target::Object(warded)];
            g.answer(ask.id, P0, Answer::Act(action)).expect("the cast is taken");
            return;
        }
        g.answer(ask.id, ask.player, Answer::Pass).unwrap();
    }
    panic!("the spell was never offered");
}
