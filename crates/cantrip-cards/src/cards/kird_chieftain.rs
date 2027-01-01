use cantrip_api::*;
use cantrip_mechanics::statics::{itself_while_you_control_a, plus_pt};
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 as long as you control a Forest." (CR 611.3a, 613.4c) and "{4}{G}: Target creature gets +2/+2 and
/// gains trample until end of turn." (CR 611.2a, 702.19).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself_while_you_control_a::<{ lands::sub(Subtype::Forest) }>,
        plus_pt::<1, 1>,
        "This creature gets +1/+1 as long as you control a Forest.",
    )],
    abilities: &[ability(
        cost("{4}{G}"),
        effects::target_creature_gets_and_gains_trample::<2, 2>,
        "{4}{G}: Target creature gets +2/+2 and gains trample until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::KIRD_CHIEFTAIN
};
