use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        replacements::source_you_control_would_deal_damage,
        replacements::triple_that_damage,
        "deals triple that damage instead",
    )],
    ..oracle::FIERY_EMANCIPATION
};
