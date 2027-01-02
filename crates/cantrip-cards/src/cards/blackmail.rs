use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

/// "Target player reveals three cards from their hand and you choose one of them. That player discards that card." (CR 608.2d,
/// 701.9a): the target chooses which three to reveal, all of them if they have fewer (the ruling), and the caster chooses one.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    hand::reveals_some_you_choose_one_to_discard(g, item, player, 3)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::BLACKMAIL };
