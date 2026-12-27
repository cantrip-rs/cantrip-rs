use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Enrage — Whenever this creature is dealt damage, proliferate." (CR 207.2c: enrage is an ability word, so it only tags
/// the trigger.) Each damage event is one trigger, so damage dealt in two events is two proliferates.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DEALT_DAMAGE,
        effects::proliferate,
        "Enrage \u{2014} Whenever this creature is dealt damage, proliferate.",
    )],
    ..oracle::URBAN_DAGGERTOOTH
};
