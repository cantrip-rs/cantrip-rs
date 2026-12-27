use cantrip_api::*;
use cantrip_mechanics::{library, spell_mastery, top_of_library};
use cantrip_oracle as oracle;

/// "Reveal the top X cards of your library. Put all land cards from among them onto the battlefield tapped and the rest on the
/// bottom of your library in a random order. Spell mastery — If there are two or more instant and/or sorcery cards in your
/// graveyard, untap those lands." (CR 701.20a, 401.4, 207.2c): the lands enter together; spell mastery is checked as this
/// resolves, the spell itself still on the stack, and untaps only those lands.
fn awaken(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, item.x as usize);
    if !revealed.is_empty() {
        g.reveal(you, &revealed);
    }
    let (lands, rest): (Vec<ObjectId>, Vec<ObjectId>) = revealed.into_iter().partition(|&card| g.chars(card).is(CardType::Land));
    let entering: Vec<(ObjectId, PlayerId, bool)> = lands.into_iter().map(|card| (card, you, true)).collect();
    let arrived = g.put_all_onto_battlefield_as(&entering)?;
    library::rest_to_bottom_in_random_order(g, you, &rest);
    g.end_sentence();
    if spell_mastery(g, you) {
        g.untap_together(&arrived);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], awaken), ..oracle::ANIMISTS_AWAKENING };
