use cantrip_api::*;
use cantrip_mechanics::{effects, surge, triggers};
use cantrip_oracle as oracle;

/// "If its surge cost was paid" (CR 702.117a, 118.9): the creature was cast by its surge way, read of the permanent as it is
/// (CR 603.4). Asked as the ability would trigger and again as it resolves; a creature cast for its normal cost makes no trigger.
fn its_surge_cost_was_paid(q: &dyn Query, asker: &Asker) -> bool {
    surge::surged(q, asker.source)
}

/// "When this creature enters, if its surge cost was paid, other creatures you control get +1/+0 and gain haste until end of
/// turn." (CR 611.2c) The creature itself is not one of them, and creatures entering later do not get it.
fn other_creatures_get_plus_one_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_other_creatures_you_control_and_gain(g, item, 1, 0, &[Keyword::Haste]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        other_creatures_get_plus_one_and_haste,
        "When this creature enters, if its surge cost was paid, other creatures you control get +1/+0 and gain haste until end of turn.",
    )
    .condition(its_surge_cost_was_paid)],
    ways: &[surge::way(mana("{1}{R}"), "Surge {1}{R}")],
    ..oracle::RECKLESS_BUSHWHACKER
};
