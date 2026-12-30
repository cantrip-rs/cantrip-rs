use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value until end of turn"
/// (CR 205.1b, 608.2h): `first_target_becomes_a_creature_the_size_of_its_mana_value`, for the rest of this turn.
fn becomes_an_artifact_creature_the_size_of_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::first_target_becomes_a_creature_the_size_of_its_mana_value(g, item, Duration::EndOfTurn);
    Ok(())
}

/// "{U}: ... artifact creature ..." and "{W}{B}: Target artifact creature gains deathtouch and lifelink until end of turn." (CR 613.1f).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{U}"),
            becomes_an_artifact_creature_the_size_of_its_mana_value,
            "{U}: Target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value until end of turn.",
        )
        .targets(&[targets::NONCREATURE_ARTIFACT]),
        ability(
            cost("{W}{B}"),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch, Keyword::Lifelink]).0 }>,
            "{W}{B}: Target artifact creature gains deathtouch and lifelink until end of turn.",
        )
        .targets(&[targets::ARTIFACT_CREATURE]),
    ],
    ..oracle::SYDRI_GALVANIC_GENIUS
};
