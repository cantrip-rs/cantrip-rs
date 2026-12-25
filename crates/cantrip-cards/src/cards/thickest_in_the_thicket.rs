use cantrip_api::*;
use cantrip_mechanics::{greatest_power, targets, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, put X +1/+1 counters on target creature, where X is that creature's power" (CR 122.1). X
/// is read as the trigger resolves; a power below 0 puts no counters.
fn put_counters_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let amount = g.chars(creature).power.unwrap_or(0).max(0);
    g.add_counters(creature, CounterKind::PlusOne, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            put_counters_equal_to_its_power,
            "When this enchantment enters, put X +1/+1 counters on target creature, where X is that creature's power.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            triggers::YOUR_END_STEP,
            |g, item| greatest_power::draw_if_you_control_a_greatest_power_creature(g, item, 2),
            "At the beginning of your end step, draw two cards if you control the creature with the greatest power or tied for the greatest power.",
        ),
    ],
    ..oracle::THICKEST_IN_THE_THICKET
};
