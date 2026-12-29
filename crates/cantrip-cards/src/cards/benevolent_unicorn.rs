use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;


pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        replacements::a_spell_would_deal_damage,
        replacements::minus::<1>,
        "deals that much damage minus 1 instead",
    )],
    ..oracle::BENEVOLENT_UNICORN
};
