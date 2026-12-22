use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw X cards, then discard a card." X is the one the spell was cast with (CR 107.3a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::player_draws_then_discards(g, item.controller, item.object, item.x, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::PULL_FROM_TOMORROW };
