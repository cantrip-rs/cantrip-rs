use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers::THIS_ENTERS_UNTAPPED};
use cantrip_oracle as oracle;

/// "This land enters tapped unless you control three or more other Plains" (CR 614.1d) and "When this land enters untapped,
/// put a +1/+1 counter on target creature you control" (CR 603.6a, 122.1a). Its "{T}: Add {W}" is the Plains type's (CR 305.6).
pub static CARD: CardDef = CardDef {
    enters: Some(lands::enters_tapped_unless_you_control_three_or_more_other::<{ lands::sub(Subtype::Plains) }>),
    abilities: &[triggered(
        THIS_ENTERS_UNTAPPED,
        effects::plus_one_counters_on_target::<1>,
        "When this land enters untapped, put a +1/+1 counter on target creature you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::IDYLLIC_GRANGE
};
