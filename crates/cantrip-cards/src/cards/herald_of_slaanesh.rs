use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands};
use cantrip_mechanics::statics::{have_haste, other_of_subtype_you_control};
use cantrip_oracle as oracle;

/// "Demon spells you cast cost {2} less to cast" (CR 601.2f: generic mana only, the ruling) and "Other Demons you control have
/// haste" (CR 613.1f). "Demon" is read through the text's words (CR 612). Locus of Slaanesh is an ability word (CR 207.2c).
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<2, { lands::sub(Subtype::Demon) }>],
    statics: &[static_ability(
        Layer::Ability,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Demon) }>,
        have_haste,
        "Other Demons you control have haste.",
    )],
    ..oracle::HERALD_OF_SLAANESH
};
