use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// Aetherwing, Golden-Scale Flagship: "Aetherwing's power is equal to the number of artifacts you control." (CR 604.3, layer 7a)
/// with its printed toughness 4, and crew 1 (CR 702.122). Its flying comes from its printed text.
pub static BACK: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_is_artifacts_you_control,
        "Aetherwing's power is equal to the number of artifacts you control.",
    )
    .lost_pt(0, 4)],
    abilities: &[crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)")],
    ..oracle::AETHERWING_GOLDEN_SCALE_FLAGSHIP
};

/// "When this Siege enters, create a 1/1 colorless Thopter artifact creature token with flying." (CR 111.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_a_thopter,
        "When this Siege enters, create a 1/1 colorless Thopter artifact creature token with flying.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_KALADESH
};
