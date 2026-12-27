use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::damage_each_creature_without_flying::<2>),
    ways: &[flashback::way(cost("{4}{R}{R}"), "Flashback {4}{R}{R}")],
    ..oracle::ROLLING_TEMBLOR
};
