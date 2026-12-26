use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "Mill two cards, then return a nonland card of an opponent's choice from your graveyard to your hand." (CR 701.17, 608.2d):
/// the mill first, so a card just milled may be among those the opponent chooses from. The opponent names one of the nonland
/// cards in your graveyard as the mill left it, and it is not a target. A forced choice (one card) is that card.
fn mill_then_an_opponent_returns_a_nonland_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.mill(you, 2);
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let nonland: Vec<ObjectId> = graveyard.into_iter().filter(|&card| !g.chars(card).is(CardType::Land)).collect();
    if let Some(chosen) = choose::opponent_chooses_one(g, you, item.object, Purpose::PutIntoHand, nonland)? {
        g.return_to_hand(&[chosen]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G/U}{G/U}"),
        mill_then_an_opponent_returns_a_nonland_card,
        "{2}{G/U}{G/U}: Mill two cards, then return a nonland card of an opponent's choice from your graveyard to your hand.",
    )],
    ..oracle::TASIGUR_THE_GOLDEN_FANG
};
