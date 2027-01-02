use cantrip_api::*;
use cantrip_mechanics::{choose, top_of_library};
use cantrip_oracle as oracle;

/// "Choose creature or land. Reveal the top four cards of your library. Put all cards of the chosen type revealed this way into
/// your hand and the rest into your graveyard." (CR 608.2c-d, 701.20a, 404.3): the type is chosen as the spell resolves, before
/// anything is revealed; a card with both types is of either. A library with fewer cards reveals what it has (CR 609.3).
fn winding_way(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let card = g.card_id(&CARD);
    let creature = choose::one_of(g, you, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 0;
    let chosen = if creature { CardType::Creature } else { CardType::Land };
    let revealed = top_of_library(g, you, 4);
    g.reveal(you, &revealed);
    let (found, rest): (Vec<ObjectId>, Vec<ObjectId>) = revealed.iter().partition(|&&id| g.chars(id).is(chosen));
    instruction(g, |g| {
        g.return_to_hand_revealed(&found);
        g.put_into_graveyard(&rest);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { labels: &["Creature", "Land"], spell: spell(&[], winding_way), ..oracle::WINDING_WAY };
