use cantrip_api::*;
use cantrip_mechanics::{history::put_into_graveyard_this_turn, statics, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return to your hand all creature cards in your graveyard that were put there from anywhere this turn" (CR 608.2h, 400.7):
/// chosen as the ability resolves (the ruling), from the event history, whatever zone each came from. A token is not a card.
fn return_the_fallen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g
        .state()
        .graveyard_cards(item.controller)
        .filter(|&card| g.chars(card).is(CardType::Creature) && put_into_graveyard_this_turn(g, card).is_some())
        .collect();
    g.return_to_hand(&cards);
    Ok(())
}

/// Flash is printed.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::other_creatures_you_control, statics::have_haste, "Other creatures you control have haste.")],
    abilities: &[triggered(
        THIS_ENTERS,
        return_the_fallen,
        "When Garna enters, return to your hand all creature cards in your graveyard that were put there from anywhere this turn.",
    )],
    ..oracle::GARNA_THE_BLOODFLAME
};
