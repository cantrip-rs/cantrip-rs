use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(ReplacementKind::Damage, replacements::source_would_deal_damage, replacements::double_that_damage, "deals double that damage instead")],
    ..oracle::DICTATE_OF_THE_TWIN_GODS
};
