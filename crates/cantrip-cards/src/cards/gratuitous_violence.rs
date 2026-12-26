use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        replacements::creature_you_control_would_deal_damage,
        replacements::double_that_damage,
        "deals double that damage instead",
    )],
    ..oracle::GRATUITOUS_VIOLENCE
};
