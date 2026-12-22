use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, target creature an
/// opponent controls gets -3/-3 until end of turn." (CR 207.2c, 603.4, 611.2a): the target is an opponent's creature only.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_creature_gets::<-3, -3>,
        "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, target creature an opponent controls gets -3/-3 until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])
    .condition(history::disappear)],
    ..oracle::VENGEFUL_REBEL
};
