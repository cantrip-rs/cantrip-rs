use std::collections::BTreeSet;

use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature an opponent controls gets -X/-0 until your next turn, where X is the number of different mana values among
/// cards in your graveyard" (CR 202.3, 608.2h, 611.2b): counted as the ability resolves, the discarded card among them if it is
/// there. A land card's mana value is 0, which is a value like any other. A target that has gone gets nothing.
fn minus_x_until_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let values: BTreeSet<u32> = g.state().graveyard_cards(item.controller).map(|card| g.mana_value(card)).collect();
    g.add_effect(item.object, creature, EffectKind::Pump(-(values.len() as i32), 0), Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            effects::draw_then_discard::<2, 1>,
            "Whenever this creature enters or attacks, draw two cards, then discard a card.",
        ),
        triggered(
            triggers::YOU_DISCARD,
            minus_x_until_your_next_turn,
            "Whenever you discard a card, target creature an opponent controls gets -X/-0 until your next turn, where X is the number of different mana values among cards in your graveyard.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::ALL_SEEING_ARBITER
};
