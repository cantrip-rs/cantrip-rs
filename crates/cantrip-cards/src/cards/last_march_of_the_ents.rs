use cantrip_api::*;
use cantrip_mechanics::{greatest_toughness, hand, select};
use cantrip_oracle as oracle;

// "This spell can't be countered" (CR 101.2) is the core keyword `CantBeCountered`.

/// "Draw cards equal to the greatest toughness among creatures you control, then put any number of creature cards from your
/// hand onto the battlefield." The toughness is read as the spell resolves, of your creatures only; with none, or a negative
/// greatest toughness, nothing is drawn (CR 107.1b). Then the creature cards are chosen from the whole hand, the cards just
/// drawn included, and put there together, by one event, not cast (CR 608.2d, 603.6a). The choice is asked whenever the hand
/// holds a card, a creature card or not (`choose::select`): asking only when it held one would tell the other seats so (CR 400.2).
fn draw_then_put_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = greatest_toughness::among_creatures_you_control(g, item.controller);
    g.draw(item.controller, greatest.max(0).unsigned_abs());
    hand::may_put_up_to_onto_battlefield(g, item.controller, item.object, select::creature_cards(select::ANY_NUMBER))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_then_put_creatures), ..oracle::LAST_MARCH_OF_THE_ENTS };
