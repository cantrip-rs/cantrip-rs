use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands, statics};
use cantrip_oracle as oracle;

/// "Soldier spells you cast cost {1} less to cast." (CR 601.2f, 118.7a) and "Soldier creatures you control get +1/+2."
/// (CR 613.4c, layer 7c), itself among them: "Soldier" is read through the words of the source's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Soldier) }>],
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Soldier) }>,
        statics::plus_pt::<1, 2>,
        "Soldier creatures you control get +1/+2.",
    )],
    ..oracle::DARU_WARCHIEF
};
