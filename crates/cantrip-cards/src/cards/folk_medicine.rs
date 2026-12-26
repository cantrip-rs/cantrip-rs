use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

/// "You gain 1 life for each creature you control." (CR 119.3): counted as the spell resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::gain_life_per_creature_you_control::<1>),
    ways: &[flashback::way(cost("{1}{W}"), "Flashback {1}{W}")],
    ..oracle::FOLK_MEDICINE
};
