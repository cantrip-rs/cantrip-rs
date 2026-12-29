use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;


pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        replacements::this_would_deal_combat_damage_to_a_player,
        replacements::double_that_damage,
        "deals double that damage to that player instead",
    )],
    ..oracle::CHARGING_TUSKODON
};
