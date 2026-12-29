use cantrip_api::*;
use cantrip_mechanics::{effects, untapped_artifact_you_control};
use cantrip_oracle as oracle;

/// "Tap an untapped artifact you control: This creature gets +1/+1 until end of turn." (CR 118.3, 611.2a): the cost has no
/// {T}, so the Myr itself and an artifact that came under your control this turn may be tapped (CR 302.6).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::tap_untapped(1, untapped_artifact_you_control),
        effects::this_gets::<1, 1>,
        "Tap an untapped artifact you control: This creature gets +1/+1 until end of turn.",
    )],
    ..oracle::LODESTONE_MYR
};
