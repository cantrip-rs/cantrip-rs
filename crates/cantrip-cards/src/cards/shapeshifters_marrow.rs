use cantrip_api::*;
use cantrip_mechanics::{copy, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "That player reveals the top card of their library. If it's a creature card, the player puts the card into their graveyard and this
/// enchantment becomes a copy of that card" (CR 701.20, 707.2): for good (CR 611.2a), with no exception, so it loses this ability.
/// Any other card stays on top.
fn opponent_reveals_a_card_to_become(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(opponent) = item.subject else { return Ok(()) };
    let Some(&top) = top_of_library(g, opponent, 1).first() else { return Ok(()) };
    g.reveal(opponent, &[top]);
    if g.chars(top).is(CardType::Creature) {
        let card = g.put_into_graveyard(&[top])[0];
        copy::this_becomes_a_copy_of(g, item, card, |copied| copied, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_UPKEEP,
        opponent_reveals_a_card_to_become,
        "At the beginning of each opponent's upkeep, that player reveals the top card of their library. If it's a creature card, the player puts the card into their graveyard and this enchantment becomes a copy of that card.",
    )],
    ..oracle::SHAPESHIFTERS_MARROW
};
