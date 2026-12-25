use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{5}{G}: Creatures you control get +1/+1 and gain trample until end of turn." (CR 611.2c, 702.19)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}{G}"),
        effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Trample]).0 }>,
        "{5}{G}: Creatures you control get +1/+1 and gain trample until end of turn.",
    )],
    ..oracle::SPECTRAL_HUNT_CALLER
};
