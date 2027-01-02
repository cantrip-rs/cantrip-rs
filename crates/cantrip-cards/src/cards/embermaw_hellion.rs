use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        replacements::another_red_source_you_control_would_deal_damage,
        replacements::plus::<1>,
        "deals that much damage plus 1 instead",
    )],
    ..oracle::EMBERMAW_HELLION
};
