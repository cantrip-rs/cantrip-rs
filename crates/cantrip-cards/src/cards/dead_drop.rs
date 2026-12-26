use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Target player sacrifices two creatures of their choice" (CR 701.21a): the targeted player chooses two creatures they
/// control and sacrifices them. With the target gone, nothing is sacrificed.
fn target_player_sacrifices_two_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 2, |c| c.is(CardType::Creature))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_sacrifices_two_creatures),
    ..oracle::DEAD_DROP
};
