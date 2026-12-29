use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This spell costs {U}{U}{U} less to cast if an opponent has drawn four or more cards this turn." (CR 601.2f, 118.7):
/// `player` is the one casting it, and one opponent alone must have drawn four. The three blue come off its blue symbols.
fn cheaper_after_an_opponent_drew_four(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if q.state().opponents(player).any(|opponent| q.history().drawn(opponent) >= 4) {
        CostDelta::less_mana(mana("{U}{U}{U}"))
    } else {
        CostDelta::NONE
    }
}

/// "Draw X cards." (CR 107.3, 121.1): X is the value announced as the spell was cast.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::draw(g, item, item.x)),
    own_cost_changes: &[cheaper_after_an_opponent_drew_four],
    ..oracle::EVEN_THE_SCORE
};
