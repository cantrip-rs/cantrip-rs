use cantrip_api::*;
use cantrip_mechanics::{effects, lands, prevention, statics, targets};
use cantrip_oracle as oracle;

/// "Target player, planeswalker, or Sliver creature" (CR 115.1): "target player or planeswalker", or a creature on the battlefield
/// that is a Sliver, the type read through the words of the text of the Sliver that has the ability (CR 612.2).
fn player_planeswalker_or_sliver_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::PLAYER_OR_PLANESWALKER.filter)(q, asker, t)
        || ((targets::CREATURE.filter)(q, asker, t) && targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Sliver]))
}

/// "Prevent the next 1 damage that would be dealt to target player, planeswalker, or Sliver creature this turn" (CR 615.7):
/// the shield is on the target the granted ability chose.
fn prevent_the_next_1_damage_to_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[
        ability(cost("{1}").and(SACRIFICE_THIS), effects::damage_first_target::<1>, "{1}, Sacrifice this permanent: This permanent deals 1 damage to any target.")
            .targets(&[targets::ANY]),
        ability(cost("{1}").and(SACRIFICE_THIS), prevent_the_next_1_damage_to_target, "{1}, Sacrifice this permanent: Prevent the next 1 damage that would be dealt to target player, planeswalker, or Sliver creature this turn.")
            .targets(&[target(player_planeswalker_or_sliver_creature)]),
    ],
    statics: &[
        static_ability(
            Layer::Ability,
            statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
            statics::grant_delayed_ability,
            "All Slivers have \"{1}, Sacrifice this permanent: This permanent deals 1 damage to any target.\"",
        ),
        static_ability(
            Layer::Ability,
            statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
            statics::has_delayed_ability::<1>,
            "All Slivers have \"{1}, Sacrifice this permanent: Prevent the next 1 damage that would be dealt to target player, planeswalker, or Sliver creature this turn.\"",
        ),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to target player, planeswalker, or Sliver creature this turn.")],
    ..oracle::CAUTERY_SLIVER
};
