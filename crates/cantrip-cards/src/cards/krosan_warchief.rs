use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Beast) }>],
    abilities: &[ability(cost("{1}{G}"), regenerate::target_effect, "{1}{G}: Regenerate target Beast.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Beast) }>)])],
    ..oracle::KROSAN_WARCHIEF
};
