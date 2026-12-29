use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If your life total is less than your starting life total, this spell costs {X} less to cast, where X is the difference."
/// (CR 601.2f, 118.7a, 103.4): read as the total cost is determined, and only the generic mana, never the {B}{B}.
fn cheaper_by_life_lost(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let player = q.state().player(player);
    CostDelta::less((player.starting_life - player.life).max(0) as u32)
}

pub static CARD: CardDef = CardDef { own_cost_changes: &[cheaper_by_life_lost], ..oracle::SHADOW_OF_MORTALITY };
