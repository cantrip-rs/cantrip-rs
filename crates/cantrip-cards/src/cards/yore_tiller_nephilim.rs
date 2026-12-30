use cantrip_api::*;
use cantrip_mechanics::{hand, targets, triggers};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield tapped and attacking" (CR 110.2a, 508.4): the card
/// enters attacking what its controller chooses, without having been declared as an attacker, so "whenever attacks" abilities do
/// not see it. With nothing to attack it only enters tapped.
fn return_tapped_and_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    hand::put_tapped_and_attacking(g, card, item.controller, item.object).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        return_tapped_and_attacking,
        "Whenever this creature attacks, return target creature card from your graveyard to the battlefield tapped and attacking.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::YORE_TILLER_NEPHILIM
};
