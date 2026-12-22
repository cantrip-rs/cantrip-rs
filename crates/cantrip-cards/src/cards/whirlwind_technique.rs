use cantrip_api::*;
use cantrip_mechanics::{airbend_targets, effects, targets};
use cantrip_oracle as oracle;

/// "Target player draws two cards, then discards a card. Airbend up to two target creatures." (CR 701.65a): each sentence does what
/// it can to the targets of its own that are still legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws_then_discards(g, item, 0, 2, 1)?;
    airbend_targets(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER, targets::CREATURE.between(0, 2)], effect), ..oracle::WHIRLWIND_TECHNIQUE };
