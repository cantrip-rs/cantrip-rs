use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, put a +1/+1 counter on each of up to two target Merfolk you control." (CR 603.1, 601.2c, 115.1,
/// 122.1a): one slot of up to two Merfolk you control, this creature among them; the slot may be filled with none
/// (`targets::permanent_of_subtype_you_control(...).between(0, 2)`), and each target still legal gets a counter.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_each_target,
        "When this creature enters, put a +1/+1 counter on each of up to two target Merfolk you control.",
    )
    .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>).between(0, 2)])],
    ..oracle::VINESHAPER_MYSTIC
};
