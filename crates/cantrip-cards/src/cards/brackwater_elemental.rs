use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers::THIS_ATTACKS_OR_BLOCKS, unearth};
use cantrip_oracle as oracle;

/// "When this creature attacks or blocks, sacrifice it at the beginning of the next end step." (CR 603.7, 701.21a): the
/// sacrifice is a delayed trigger about this object, so it sacrifices only that object (CR 603.7c), and it lands at the
/// next end step of the turn it attacked or blocked in.
fn sacrifice_at_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::at_next_end_step(g, item, 1, Target::Object(item.object));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS_OR_BLOCKS,
            sacrifice_at_next_end_step,
            "When this creature attacks or blocks, sacrifice it at the beginning of the next end step.",
        ),
        unearth::ability(mana("{2}{U}"), "Unearth {2}{U}"),
    ],
    // Unearth needs its exile first (index 0); the sacrifice the attack or block schedules is index 1.
    delayed: &[unearth::EXILE, delayed_trigger(delayed::sacrifice_subject, "Sacrifice it.")],
    ..oracle::BRACKWATER_ELEMENTAL
};
