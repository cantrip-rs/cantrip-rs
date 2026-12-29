use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands};
use cantrip_oracle as oracle;

/// "Aura spells you cast cost {1} less to cast." (CR 601.2f, 118.7a)
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Aura) }>],
    ..oracle::TRANSCENDENT_ENVOY
};
