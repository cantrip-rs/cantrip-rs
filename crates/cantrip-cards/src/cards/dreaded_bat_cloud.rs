use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "This spell costs {3} less to cast if a creature died this turn" (CR 601.2f, 700.4): `cost_reduction::less_if_a_creature_died_this_turn`.
pub static CARD: CardDef = CardDef { own_cost_changes: &[cost_reduction::less_if_a_creature_died_this_turn::<3>], ..oracle::DREADED_BAT_CLOUD };
