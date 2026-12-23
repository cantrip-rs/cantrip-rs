use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature you control enters, tap target creature an opponent controls" (CR 603.6a):
/// `triggers::this_or_another_of_types_you_control_enters` admits this creature itself and any other creature you control as it enters.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::CREATURE }>),
        effects::tap_targets,
        "Whenever this creature or another creature you control enters, tap target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::KAPSHO_KITEFINS
};
