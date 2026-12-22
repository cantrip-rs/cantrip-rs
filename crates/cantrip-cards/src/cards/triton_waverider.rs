use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever an enchantment you control enters, this creature gains flying until end of turn." (CR 603.6a, 611.2a)
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        effects::this_gains_flying,
        "Constellation — Whenever an enchantment you control enters, this creature gains flying until end of turn.",
    )],
    ..oracle::TRITON_WAVERIDER
};
