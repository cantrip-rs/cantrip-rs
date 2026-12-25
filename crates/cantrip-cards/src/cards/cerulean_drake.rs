use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "A spell that targets you" (CR 115.1): you as a player, not your permanents.
fn spell_that_targets_you(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::spell_with_a_target(q, t, |target| target == Target::Player(asker.controller))
}

/// "Sacrifice this creature: Counter target spell that targets you." (CR 602.2, 701.21a, 115.1): the sacrifice is the whole cost, so
/// the Drake is gone before the spell is countered; the spell's target is the player who controls the Drake.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::counter_first_target, "Sacrifice this creature: Counter target spell that targets you.")
        .targets(&[target(spell_that_targets_you)])],
    // "Protection from red" (CR 702.16a): printed, so its color word is a word of its text (CR 612.2).
    protection: ColorSet::of(Color::Red),
    ..oracle::CERULEAN_DRAKE
};
