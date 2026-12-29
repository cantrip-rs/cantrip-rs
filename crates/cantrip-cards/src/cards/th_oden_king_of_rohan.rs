use cantrip_api::*;
use cantrip_mechanics::triggers::this_or_another_of_subtype_you_control_enters;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Whenever Théoden or another Human you control enters, target creature gains double strike until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Human) }>),
        effects::target_gains_double_strike,
        "Whenever Théoden or another Human you control enters, target creature gains double strike until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::TH_ODEN_KING_OF_ROHAN
};
