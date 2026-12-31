use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent all damage target spell would deal this turn. You gain life equal to the damage prevented this way." (CR 615.1,
/// 400.7c, 120.4): the effect is about the targeted spell, so it covers the damage of the permanent a permanent spell
/// becomes (`prevention::by_chosen_source`); the life is gained as each damage event is prevented.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], prevention::all_combat_damage_dealt_by_target_this_turn),
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all damage that spell would deal",
        damage: "damage from that spell",
        gain_prevented: true,
        text: "Prevent all damage target spell would deal this turn. You gain life equal to the damage prevented this way.",
        ..prevention::FROM_CHOSEN_SOURCE
    }],
    ..oracle::HALLOW
};
