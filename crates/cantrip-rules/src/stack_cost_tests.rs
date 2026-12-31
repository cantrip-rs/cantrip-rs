//! Cost changes that function on the stack (CR 113.6b, 601.2f): "as long as this is on the stack, spells that target it cost
//! {2} more to cast" (`CardDef::cost_changes_function_in`). Over a test card written as Kaervek's Torch's is.

use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn dearer(_: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    if matches!(costed, Costed::Spell(_)) && targets.contains(&Target::Object(source)) { CostDelta::more(2) } else { CostDelta::NONE }
}

static TORCH: CardDef = CardDef {
    name: "Stack Cost Torch",
    types: TypeSet::of(&[CardType::Sorcery]),
    cost_changes: &[dearer],
    cost_changes_function_in: ZoneKinds::of(&[ZoneKind::Stack]),
    ..CardDef::BLANK
};
/// The same change of the battlefield (CR 113.6), as every other is printed.
static BATTLEFIELD: CardDef = CardDef { name: "Battlefield Cost Torch", cost_changes_function_in: cantrip_api::ON_THE_BATTLEFIELD, ..TORCH };
static BOLT: CardDef = CardDef { name: "Stack Cost Bolt", cost: mana("{1}{R}"), has_cost: true, types: TypeSet::of(&[CardType::Instant]), ..CardDef::BLANK };

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&TORCH, &BATTLEFIELD, &BOLT])));
    Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() })
}

fn put(game: &mut Game, def: &'static CardDef, player: PlayerId, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), player, zone));
    game.state.zone_push(zone, id);
    if zone == Zone::STACK {
        let item = crate::actions::stack_item(StackKind::Spell, id, AbilityRef::spell(game.cards.id_of(def)), player, &[]);
        game.state.stack_push(item);
    }
    game.state.see_statics();
    id
}

fn more(game: &mut Game, spell: ObjectId, targets: &[ObjectId]) -> u32 {
    let targets: Vec<Target> = targets.iter().map(|&t| Target::Object(t)).collect();
    crate::cast::cost::apply_cost_changes_total(&cx(game), YOU, Costed::Spell(spell), BOLT.cost, &targets).0.generic - 1
}

#[test]
fn spells_on_the_stack_make_what_targets_them_cost_more_each_for_itself() {
    let mut game = game();
    let bolt = put(&mut game, &BOLT, YOU, Zone::hand(YOU));
    let (theirs, yours) = (put(&mut game, &TORCH, THEM, Zone::STACK), put(&mut game, &TORCH, YOU, Zone::STACK));
    assert_eq!(more(&mut game, bolt, &[]), 0);
    assert_eq!(more(&mut game, bolt, &[theirs]), 2);
    assert_eq!(more(&mut game, bolt, &[yours]), 2);
    assert_eq!(more(&mut game, bolt, &[theirs, yours]), 4);
}

#[test]
fn it_functions_on_the_stack_alone_and_a_battlefields_change_does_not_function_there() {
    let mut game = game();
    let bolt = put(&mut game, &BOLT, YOU, Zone::hand(YOU));
    for zone in [Zone::graveyard(THEM), Zone::BATTLEFIELD, Zone::exile(THEM), Zone::COMMAND] {
        let torch = put(&mut game, &TORCH, THEM, zone);
        assert_eq!(more(&mut game, bolt, &[torch]), 0, "{zone:?}");
    }
    assert!(crate::cast::cost::cost_change_sources(&cx(&mut game)).is_empty(), "nothing is asked anything");
    let other = put(&mut game, &BATTLEFIELD, THEM, Zone::STACK);
    assert_eq!(more(&mut game, bolt, &[other]), 0);
    let there = put(&mut game, &BATTLEFIELD, THEM, Zone::BATTLEFIELD);
    assert_eq!(more(&mut game, bolt, &[there]), 2);
}

#[test]
fn a_spell_that_lost_its_abilities_changes_nothing() {
    let mut game = game();
    let bolt = put(&mut game, &BOLT, YOU, Zone::hand(YOU));
    let torch = put(&mut game, &TORCH, THEM, Zone::STACK);
    let timestamp = game.state.timestamp();
    game.state.effect_push(ContinuousEffect { source: torch, controller: YOU, timestamp, affected: torch, kind: EffectKind::LoseAllAbilities, duration: Duration::EndOfTurn, words: Words::NONE });
    assert_eq!(more(&mut game, bolt, &[torch]), 0);
}
