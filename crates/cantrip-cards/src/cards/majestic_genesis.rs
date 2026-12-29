use cantrip_api::*;
use cantrip_mechanics::{choose, commander, library, select, top_of_library};
use cantrip_oracle as oracle;

/// "Reveal the top X cards of your library, where X is the greatest mana value of a commander you own on the battlefield or in
/// the command zone. You may put any number of permanent cards from among them onto the battlefield. Put the rest on the
/// bottom of your library in a random order." (CR 701.20a, 903.3, 110.2a, 303.4f, 401.4): the cards chosen enter together.
fn genesis(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = commander::greatest_mana_value_on_battlefield_or_in_command_zone(g, you);
    let revealed = top_of_library(g, you, x as usize);
    if revealed.is_empty() {
        return Ok(());
    }
    g.reveal(you, &revealed);
    let rule = Selection::of(select::ANY_NUMBER, &[select::PERMANENT_CARD]).called("permanent");
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, revealed.clone(), rule)?;
    if !chosen.is_empty() {
        let entering: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
        g.put_all_onto_battlefield(&entering)?;
    }
    g.end_sentence();
    library::rest_to_bottom_in_random_order(g, you, &revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], genesis), ..oracle::MAJESTIC_GENESIS };
