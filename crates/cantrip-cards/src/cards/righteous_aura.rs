use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // The source is chosen as the ability resolves (CR 609.7a, 615.8); the life is paid as it is activated (CR 118.3).
    abilities: &[ability(
        cost("{W}").and(life(2)),
        prevention::resolve_next_time_chosen_source_would_damage_you,
        "{W}, Pay 2 life: The next time a source of your choice would deal damage to you this turn, prevent that damage.",
    )],
    granted_preventions: &[GrantedPreventionDef {
        text: "The next time a source of your choice would deal damage to you this turn, prevent that damage.",
        ..prevention::FROM_CHOSEN_SOURCE
    }],
    ..oracle::RIGHTEOUS_AURA
};
