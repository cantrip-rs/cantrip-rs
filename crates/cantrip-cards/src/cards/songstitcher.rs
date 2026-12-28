use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Target attacking creature with flying" (CR 115.1, 506.4, 702.9): an attacking creature, of any player's, that has flying.
fn attacking_creature_with_flying(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_creature_filter(q, asker, t) && matches!(t, Target::Object(id) if targets::has_flying_creature(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}"),
        prevention::all_combat_damage_dealt_by_target_this_turn,
        "{1}{W}: Prevent all combat damage that would be dealt this turn by target attacking creature with flying.",
    )
    .targets(&[target(attacking_creature_with_flying)])],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_BY.text(
        "Prevent all combat damage that would be dealt this turn by target attacking creature with flying.",
    )],
    ..oracle::SONGSTITCHER
};
