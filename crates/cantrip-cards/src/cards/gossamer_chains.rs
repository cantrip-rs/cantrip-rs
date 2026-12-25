use cantrip_api::*;
use cantrip_mechanics::{combat, prevention};
use cantrip_oracle as oracle;

/// "Target unblocked creature" (CR 509.1h): an attacking creature that no blocker is declared for, so none before blockers are
/// declared (`combat::is_unblocked`).
fn unblocked_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if combat::is_unblocked(q, id))
}

static TARGETS: &[TargetSpec] = &[target(unblocked_creature)];

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        RETURN_THIS,
        prevention::all_combat_damage_dealt_by_target_this_turn,
        "Return this enchantment to its owner's hand: Prevent all combat damage that would be dealt by target unblocked creature this turn.",
    )
    .targets(TARGETS)],
    granted_preventions: &[GrantedPreventionDef {
        text: "Prevent all combat damage that would be dealt by target unblocked creature this turn.",
        ..prevention::COMBAT_DAMAGE_DEALT_BY
    }],
    ..oracle::GOSSAMER_CHAINS
};
