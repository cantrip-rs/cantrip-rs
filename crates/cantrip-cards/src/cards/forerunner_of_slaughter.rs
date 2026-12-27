use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "Target colorless creature" (CR 115.1, 702.114a devoid): a creature permanent with no colors, as the layers give them now.
fn colorless_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && { let c = q.chars(id); c.is(CardType::Creature) && c.colors.is_empty() })
}

/// "{1}: Target colorless creature gains haste until end of turn." (CR 611.2a, 702.10a haste.)
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{1}"),
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
        "{1}: Target colorless creature gains haste until end of turn.",
    )
    .targets(&[target(colorless_creature)])],
    ..oracle::FORERUNNER_OF_SLAUGHTER
};
