use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards two cards. You mill two cards." (CR 701.9a, 701.17a, 115.1): the target opponent discards, then the
/// controller mills two from its own library.
fn target_opponent_discards_two_then_you_mill_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_discards::<2>(g, item)?;
    effects::you_mill::<2>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], target_opponent_discards_two_then_you_mill_two),
    ..oracle::RAKSHASAS_SECRET
};
