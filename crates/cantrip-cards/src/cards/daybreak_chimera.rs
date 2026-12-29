use cantrip_api::*;
use cantrip_mechanics::devotion;
use cantrip_oracle as oracle;

/// "This spell costs {X} less to cast, where X is your devotion to white" (CR 601.2f, 118.7a): the shared reduction, counted
/// as the total cost is determined, the Chimera itself not yet on the battlefield.
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[devotion::less_by_devotion_to::<{ 1 << Color::White as u8 }>],
    ..oracle::DAYBREAK_CHIMERA
};
