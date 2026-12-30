use cantrip_api::*;
use cantrip_mechanics::{domain, effects, targets};
use cantrip_oracle as oracle;

/// "Target player loses X life and you gain X life, where X is the number of basic land types among lands you control" (CR 608.2h,
/// 305.6): X is made as it resolves, for its controller.
fn drain_domain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = domain::count(g, item.controller) as i32;
    effects::target_player_loses_life_you_gain_life(g, item, x)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], drain_domain), ..oracle::EXOTIC_DISEASE };
