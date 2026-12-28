use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(SACRIFICE_THIS),
        prevention::all_damage_to_you_from_chosen_source_this_turn,
        "{W}, Sacrifice this creature: Prevent all damage a source of your choice would deal to you this turn.",
    )],
    granted_preventions: &[GrantedPreventionDef {
        text: "Prevent all damage a source of your choice would deal to you this turn.",
        ..prevention::FROM_CHOSEN_SOURCE
    }],
    ..oracle::AURIOK_REPLICA
};
