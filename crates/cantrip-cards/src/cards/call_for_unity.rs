use cantrip_api::*;
use cantrip_mechanics::{effects, history, statics::{plus_pt_per_counter_on_this, your_creatures}, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        effects::counters_on_self::<{ CounterKind::Unity as usize }, 1>,
        "Revolt \u{2014} At the beginning of your end step, if a permanent left the battlefield under your control this turn, put a unity counter on this enchantment.",
    )
    // Revolt's intervening "if" (CR 207.2c, 603.4), the question disappear asks: at the trigger and again as it resolves.
    .condition(history::disappear)],
    statics: &[static_ability(
        Layer::PtModify,
        your_creatures,
        plus_pt_per_counter_on_this::<{ CounterKind::Unity as usize }, 1, 1>,
        "Creatures you control get +1/+1 for each unity counter on this enchantment.",
    )],
    ..oracle::CALL_FOR_UNITY
};
