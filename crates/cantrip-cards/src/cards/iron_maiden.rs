use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This artifact deals X damage to that player, where X is the number of cards in their hand minus 4" (CR 608.2h, 107.1b):
/// counted as this resolves; four or fewer cards is no damage.
fn deal_cards_in_hand_minus_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let x = g.state().zone(Zone::hand(player)).len().saturating_sub(4) as u32;
    effects::damage_that_player(g, item, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_UPKEEP,
        deal_cards_in_hand_minus_four,
        "At the beginning of each opponent's upkeep, this artifact deals X damage to that player, where X is the number of cards in their hand minus 4.",
    )],
    ..oracle::IRON_MAIDEN
};
