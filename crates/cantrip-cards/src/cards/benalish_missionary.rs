use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Target blocked creature" (CR 509.1h): an attacking creature that has been blocked, and stays blocked when its blockers leave
/// (`Query::is_blocked`, which only attacking creatures can satisfy).
fn blocked_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_blocked(id))
}

static TARGETS: &[TargetSpec] = &[target(blocked_creature)];

/// "{1}{W}, {T}: Prevent all combat damage that would be dealt by target blocked creature this turn" (CR 615.1): the Horn of
/// Deafening shape with the target narrowed to a blocked creature.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP),
        prevention::all_combat_damage_dealt_by_target_this_turn,
        "{1}{W}, {T}: Prevent all combat damage that would be dealt by target blocked creature this turn.",
    )
    .targets(TARGETS)],
    granted_preventions: &[GrantedPreventionDef {
        text: "Prevent all combat damage that would be dealt by target blocked creature this turn.",
        ..prevention::COMBAT_DAMAGE_DEALT_BY
    }],
    ..oracle::BENALISH_MISSIONARY
};
