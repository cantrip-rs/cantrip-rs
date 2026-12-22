use cantrip_api::*;
use cantrip_mechanics::statics::{attacking_creatures, plus_pt};
use cantrip_oracle as oracle;

/// "During your turn, attacking creatures" (CR 102.1, 109.5): every attacking creature while the active player is the Bravado's
/// controller, so an attack on an opponent's turn gets nothing.
fn attacking_creatures_during_your_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.controller(source) == q.state().turn.active && attacking_creatures(q, source, affected, so_far)
}

/// A static ability (CR 604.1) that changes power in layer 7c (CR 613.4c), for as long as Raph's Bravado is on the battlefield
/// (CR 611.3b).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        attacking_creatures_during_your_turn,
        plus_pt::<1, 0>,
        "During your turn, attacking creatures get +1/+0.",
    )],
    ..oracle::RAPHS_BRAVADO
};
