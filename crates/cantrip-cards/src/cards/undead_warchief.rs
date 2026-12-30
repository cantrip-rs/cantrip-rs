use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Zombie) }>],
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Zombie) }>,
        statics::plus_pt::<2, 1>,
        "Zombie creatures you control get +2/+1.",
    )],
    ..oracle::UNDEAD_WARCHIEF
};
