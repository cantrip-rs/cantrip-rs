use cantrip_api::*;
use cantrip_mechanics::{parley, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library. If all cards revealed this way are creature cards, put those cards onto
/// the battlefield under their owners' control." A player with no library reveals nothing, and the others' cards are still
/// judged. The cards enter together, put there by this ability's controller.
fn reveal_each_top_card_and_put_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let revealed = parley::reveal_top_cards(g);
    if revealed.iter().all(|&card| g.chars(card).is(CardType::Creature)) {
        let rows: Vec<_> = revealed.iter().map(|&card| (card, g.obj(card).owner, false, item.controller)).collect();
        g.put_all_onto_battlefield_by(&rows, &[])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        reveal_each_top_card_and_put_creatures,
        "At the beginning of your upkeep, each player reveals the top card of their library. If all cards revealed this way are creature cards, put those cards onto the battlefield under their owners' control.",
    )],
    ..oracle::GAME_PRESERVE
};
