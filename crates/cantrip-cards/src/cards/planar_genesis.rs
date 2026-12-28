use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, top_of_library};
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library. You may put a land card from among them onto the battlefield tapped. If you
/// don't, put a card from among them into your hand. Put the rest on the bottom of your library in a random order."
/// (CR 701.20, 401.4, 608.2c): a smaller library shows what it has (CR 609.3). "If you don't" asks what the player chose
/// (CR 118.12), so with no land chosen - none there, or declined - a card of any kind goes into the hand, not revealed, and
/// that is not optional. A land card that can't enter (Dryad Arbor under Grafdigger's Cage) is no option to choose (CR 608.2d), so
/// it is left out of the first choice and may still go into the hand.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 4);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(you, &looked);
    let options: Vec<ObjectId> = looked.iter().copied().filter(|&card| !g.chars(card).is(CardType::Land) || g.could_enter(card, you)).collect();
    let land = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, options, select::land_cards(select::up_to(1)))?;
    match land.first() {
        Some(&land) => {
            g.put_onto_battlefield_by(land, you, true, you)?;
        }
        None => {
            let taken = choose::select(g, you, item.object, Purpose::PutIntoHand, looked.clone(), select::cards(select::exactly(1)))?;
            g.return_to_hand(&taken);
        }
    }
    g.end_sentence();
    library::rest_to_bottom_in_random_order(g, you, &looked);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::PLANAR_GENESIS };
