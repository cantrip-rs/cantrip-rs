use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, destroy target creature an opponent controls and you gain 4 life" (CR 603.3, 608.2b): the target is
/// chosen as the trigger goes on the stack; if it is no longer legal on resolution the whole ability does nothing, so no life is
/// gained. Indestructible creatures stay, but the life is still gained.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::destroy_first_target_and_gain_life::<4>,
        "When this creature dies, destroy target creature an opponent controls and you gain 4 life.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::VENGEANT_VAMPIRE
};
