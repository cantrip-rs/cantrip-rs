use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice it unless you return a basic land card from your graveyard to your hand" (CR 608.2c,
/// 118.12): the choice is made on resolution from the basic land cards in your graveyard as it stands, and you may choose none,
/// which sacrifices the creature. With no basic land card there nothing is asked and the creature is sacrificed (CR 118.3).
fn return_a_basic_land_card_or_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let chosen = choose::select(g, you, item.object, Purpose::PutIntoHand, graveyard, select::BASIC_LAND_CARD)?;
    if chosen.is_empty() {
        g.sacrifice(you, &[item.object]);
    } else {
        g.return_to_hand(&chosen);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        return_a_basic_land_card_or_sacrifice,
        "When this creature enters, sacrifice it unless you return a basic land card from your graveyard to your hand.",
    )],
    ..oracle::HARVEST_WURM
};
