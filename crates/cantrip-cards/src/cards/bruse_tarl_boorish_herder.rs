use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever Bruse Tarl enters or attacks, target creature you control gains double strike and lifelink until end of turn."
/// (CR 603.1, 702.4b, 702.15b, 611.2a). Partner (CR 702.124) is a deck-building rule with no in-game effect.
fn target_creature_gains_double_strike_and_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::DoubleStrike, Keyword::Lifelink]).0 }>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        target_creature_gains_double_strike_and_lifelink,
        "Whenever Bruse Tarl enters or attacks, target creature you control gains double strike and lifelink until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::BRUSE_TARL_BOORISH_HERDER
};
