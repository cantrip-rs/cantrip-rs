use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_BECOMES_UNTAPPED;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Inspired — Whenever this creature becomes untapped, target creature an opponent controls gets -3/-0 until end of turn." (CR 603.2,
/// 611.2a): the trigger waits for the upkeep of the untap step, and a creature that was never tapped does not trigger it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_BECOMES_UNTAPPED,
        effects::target_creature_gets::<-3, 0>,
        "Inspired — Whenever this creature becomes untapped, target creature an opponent controls gets -3/-0 until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::DEEPWATER_HYPNOTIST
};
