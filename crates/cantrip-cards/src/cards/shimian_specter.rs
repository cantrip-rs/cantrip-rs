use cantrip_api::*;
use cantrip_mechanics::{hand, library, triggers};
use cantrip_oracle as oracle;

/// "That player reveals their hand. You choose a nonland card from it. Search that player's graveyard, hand, and library for all cards
/// with the same name as that card and exile them. Then that player shuffles" (CR 701.20, 701.23, 201.2a): the chosen card is one of
/// those with its name. With no nonland card to choose, the zones are still searched, for nothing, and the library is shuffled (the
/// ruling).
fn choose_a_nonland_card_and_exile_all_with_its_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(that) = item.subject else { return Ok(()) };
    let chosen = hand::choose_from_revealed_hand_of_kind(g, item, that, Purpose::TakeFromHand, "nonland", |q, c| !q.chars(c).is(CardType::Land))?;
    let names = chosen.first().map_or_else(Vec::new, |&card| library::object_names(g, card));
    library::exile_all_named_from_graveyard_hand_and_library(g, item.controller, that, item.object, &names)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        choose_a_nonland_card_and_exile_all_with_its_name,
        "Whenever this creature deals combat damage to a player, that player reveals their hand. You choose a nonland card from it. Search that player's graveyard, hand, and library for all cards with the same name as that card and exile them. Then that player shuffles.",
    )],
    ..oracle::SHIMIAN_SPECTER
};
