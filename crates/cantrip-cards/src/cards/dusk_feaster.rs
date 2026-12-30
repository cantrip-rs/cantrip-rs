use cantrip_api::*;
use cantrip_mechanics::two_less_with_delirium;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[two_less_with_delirium],
    ..oracle::DUSK_FEASTER
};
