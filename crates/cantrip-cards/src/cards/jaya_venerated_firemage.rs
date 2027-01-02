use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        replacements::another_red_source_you_control_would_deal_damage,
        replacements::plus::<1>,
        "deals that much damage plus 1 instead",
    )],
    abilities: &[ability(loyalty(-2), effects::damage_first_target::<2>, "\u{2212}2: Jaya deals 2 damage to any target.").targets(&[targets::ANY])],
    ..oracle::JAYA_VENERATED_FIREMAGE
};
