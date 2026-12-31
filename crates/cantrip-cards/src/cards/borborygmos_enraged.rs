use cantrip_api::*;
use cantrip_mechanics::{effects, targets, targets::filters, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top three cards of your library. Put all land cards revealed this way into your hand and the rest into your
/// graveyard." (CR 701.20a, 404.3)
fn reveal_three_for_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 3);
    g.reveal(you, &revealed);
    let (lands, rest): (Vec<ObjectId>, Vec<ObjectId>) = revealed.iter().partition(|&&card| g.chars(card).is(CardType::Land));
    g.return_to_hand_revealed(&lands);
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            reveal_three_for_lands,
            "Whenever Borborygmos Enraged deals combat damage to a player, reveal the top three cards of your library. Put all land cards revealed this way into your hand and the rest into your graveyard.",
        ),
        ability(discard(1, filters::land), effects::damage_first_target::<3>, "Discard a land card: Borborygmos Enraged deals 3 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::BORBORYGMOS_ENRAGED
};
