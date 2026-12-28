use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::a_creature_attacks};
use cantrip_oracle as oracle;

/// "Whenever a creature attacks, this artifact deals 1 damage to it." One trigger for each creature declared as an attacker, of any
/// player (CR 508.3a, 603.2c). The attacker is the trigger's subject, and the damage comes from this artifact (CR 120.3).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, a_creature_attacks),
        effects::damage_that_creature::<1>,
        "Whenever a creature attacks, this artifact deals 1 damage to it.",
    )],
    ..oracle::CALTROPS
};
