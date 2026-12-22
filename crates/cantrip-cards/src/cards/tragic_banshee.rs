use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Morbid is no intervening "if" here (CR 603.4): the ability triggers and resolves either way, and the shared effect looks at whether a
/// creature died this turn as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_creature_gets_instead_if_a_creature_died::<-1, -1, -13, -13>,
        "Morbid \u{2014} When this creature enters, target creature an opponent controls gets -1/-1 until end of turn. If a creature died this turn, that creature gets -13/-13 until end of turn instead.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::TRAGIC_BANSHEE
};
