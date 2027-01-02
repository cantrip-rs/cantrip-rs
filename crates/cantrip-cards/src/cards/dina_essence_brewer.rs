use cantrip_api::*;
use cantrip_mechanics::targets::{self, filters};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You gain X life and put X +1/+1 counters on target creature you control, where X is the sacrificed creature's power"
/// (CR 119.1, 122.1, 608.2h): X is the power the sacrificed creature last had on the battlefield (CR 113.7a), a negative power
/// giving zero (CR 107.1b). With the target illegal the ability doesn't resolve, and no life is gained (CR 608.2b).
fn gain_life_and_put_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = match g.cost_objects(item).first().copied() {
        Some(creature) => targets::power_or_last_known(g, creature).max(0),
        None => 0,
    };
    g.gain_life(item.controller, x);
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_counters(creature, CounterKind::PlusOne, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_SACRIFICE_A_CREATURE,
            effects::draw_a_card,
            "Whenever you sacrifice a creature, draw a card. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1),
        ability(
            cost("{2}, {T}").and(Cost::sacrifice(1, filters::another_creature)),
            gain_life_and_put_counters,
            "{2}, {T}, Sacrifice another creature: You gain X life and put X +1/+1 counters on target creature you control, where X is the sacrificed creature's power.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::DINA_ESSENCE_BREWER
};
