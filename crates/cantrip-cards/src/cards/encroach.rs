use cantrip_api::*;
use cantrip_mechanics::{hand, lands, targets};
use cantrip_oracle as oracle;

/// "Target player reveals their hand. You choose a nonbasic land card from it. That player discards that card." (CR 701.20a,
/// 701.9a, 205.4a): a land card without the basic supertype, so a basic land is never a choice. With none in the hand nothing is
/// asked (CR 608.2d), and nothing happens if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    hand::discard_chosen_from_revealed_hand_of_kind(g, item, player, Purpose::TakeFromHand, "nonbasic land", |q, c| {
        q.chars(c).is(CardType::Land) && !lands::is_basic_land_card(q, c)
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::ENCROACH };
