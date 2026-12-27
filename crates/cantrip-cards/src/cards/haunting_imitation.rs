use cantrip_api::*;
use cantrip_mechanics::{effects, parley};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library. For each creature card revealed this way, create a token that's a copy of that card,
/// except it's 1/1, it's a Spirit in addition to its other types, and it has flying. If no creature cards were revealed this way, return
/// Haunting Imitation to its owner's hand." (CR 701.20a, 707.9a-b): the cards stay on top of the libraries, and the tokens enter together.
fn copy_the_revealed_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let revealed = parley::reveal_top_cards(g);
    let spirit = g.words(item.object).subtype(Subtype::Spirit);
    let copies: Vec<(Copiable, PlayerId)> = revealed
        .into_iter()
        .filter(|&card| g.chars(card).is(CardType::Creature))
        .map(|card| (g.copiable_values(card).sized(1, 1).with_subtype(spirit).with_keyword(Keyword::Flying), item.controller))
        .collect();
    if copies.is_empty() {
        return effects::return_this_to_hand(g, item);
    }
    g.create_token_copies_together(&copies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], copy_the_revealed_creatures), ..oracle::HAUNTING_IMITATION };
