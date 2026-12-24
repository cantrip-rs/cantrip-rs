use cantrip_api::*;
use cantrip_mechanics::{counters, effects, greatest_power, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, draw a card if you control a creature with the greatest power among creatures on the
/// battlefield. Otherwise, put a +1/+1 counter on a creature you control." The condition is judged as the trigger resolves
/// (CR 608.2c); a tie for the greatest power counts. The creature for the counter is chosen as it resolves, not targeted
/// (CR 115.1, 608.2d), and with no creature to choose there is nothing to do (CR 609.3).
fn draw_or_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if greatest_power::controls_a_greatest_power_creature(g, item.controller) {
        return effects::draw(g, item, 1);
    }
    counters::put_on_creature_you_control(g, item, CounterKind::PlusOne, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        draw_or_counter,
        "At the beginning of your upkeep, draw a card if you control a creature with the greatest power among creatures on the battlefield. Otherwise, put a +1/+1 counter on a creature you control.",
    )],
    ..oracle::PRIMAL_EMPATHY
};
