use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, top_of_library};
use cantrip_oracle as oracle;

const LAND: Selection = Selection::of(select::up_to(1), &[select::LAND]).called("land");
const ELF: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Elf)]).called("Elf");

/// "Reveal the top six cards of your library. You may put up to one land card from among them onto the battlefield tapped and
/// up to one Elf card from among them into your hand. Put the rest on the bottom of your library in a random order." (CR
/// 701.20a, 608.2c-d, 401.4): a card that is a land and an Elf may be taken as either, and the two move at once. A land that
/// can't enter is no choice for the battlefield.
fn bounty(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 6);
    if revealed.is_empty() {
        return Ok(());
    }
    g.reveal(you, &revealed);
    let lands: Vec<ObjectId> = revealed.iter().copied().filter(|&c| !g.chars(c).is(CardType::Land) || g.could_enter(c, you)).collect();
    let land = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, lands, LAND)?;
    let others: Vec<ObjectId> = revealed.iter().copied().filter(|c| !land.contains(c)).collect();
    let elf = choose::select(g, you, item.object, Purpose::PutIntoHand, others, ELF)?;
    let onto: Vec<(ObjectId, PlayerId, bool, PlayerId)> = land.into_iter().map(|card| (card, you, true, you)).collect();
    g.put_onto_battlefield_and_into_hand(&onto, &elf, MoveReason::Other, true)?;
    g.end_sentence();
    library::rest_to_bottom_in_random_order(g, you, &revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], bounty), ..oracle::BOUNTY_OF_SKEMFAR };
