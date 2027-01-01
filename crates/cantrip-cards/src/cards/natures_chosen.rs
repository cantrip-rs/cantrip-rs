use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets};
use cantrip_oracle as oracle;

/// "Activate only if enchanted creature is white and untapped" (CR 602.5b): the color read through this Aura's words (CR 612.2).
fn enchanted_creature_is_white_and_untapped(q: &dyn Query, asker: &Asker) -> bool {
    let white = q.words(asker.source).color(Color::White);
    attach::enchanted_permanent_untapped(q, asker) && q.attached_to(asker.source).is_some_and(|id| q.chars(id).colors.has(white))
}

/// "Enchant creature you control" (CR 702.5a). "{0}: Untap enchanted creature. Activate only during your turn and only once
/// each turn." "Tap enchanted creature: Untap target artifact, creature, or land. Activate only if enchanted creature is white
/// and untapped and only once each turn." (CR 602.5b, 701.26)
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[
        ability(cost("{0}"), attach::untap_enchanted, "{0}: Untap enchanted creature. Activate only during your turn and only once each turn.")
            .once_each_turn()
            .timing(Timing::OwnTurn),
        ability(
            tap_untapped(1, attach::attached_to_it),
            effects::untap_targets,
            "Tap enchanted creature: Untap target artifact, creature, or land. Activate only if enchanted creature is white and untapped and only once each turn.",
        )
        .targets(&[targets::ARTIFACT_CREATURE_OR_LAND])
        .condition(enchanted_creature_is_white_and_untapped)
        .once_each_turn(),
    ],
    ..oracle::NATURES_CHOSEN
};
