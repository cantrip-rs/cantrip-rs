use cantrip_api::*;
use cantrip_mechanics::{bolster, effects, trample_until_end_of_turn};
use cantrip_oracle as oracle;

/// "Bolster X, where X is the number of cards in your hand. Each creature you control with a +1/+1 counter on it gains trample
/// until end of turn." X is counted as the spell resolves (CR 608.2h), when the Touch itself is no longer in hand; the trample
/// is given to the creatures that have a +1/+1 counter as it resolves.
fn bolster_by_hand_then_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.state().zone(Zone::hand(item.controller)).len() as i32;
    bolster::bolster(g, item.controller, item.object, x)?;
    let with_counters = effects::creatures_you_control_with_plus_one_counters(g, item.controller);
    instruction(g, |g| {
        for creature in with_counters {
            trample_until_end_of_turn(g, item.object, creature);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], bolster_by_hand_then_trample),
    ..oracle::SUNBRINGERS_TOUCH
};
