use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature enters or attacks, mill five cards. You may put a creature card and/or a land card from among them into
/// your hand." (CR 701.17a, 608.2c): both cards are chosen from the five milled before either moves
/// (`choose::a_creature_card_and_or_a_land_card`), and they go to the hand together.
fn mill_five_then_may_take_a_creature_card_and_or_a_land_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill(item.controller, 5);
    g.end_sentence();
    let chosen = choose::a_creature_card_and_or_a_land_card(g, item.controller, item.object, Purpose::PutIntoHand, milled)?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        mill_five_then_may_take_a_creature_card_and_or_a_land_card,
        "Whenever this creature enters or attacks, mill five cards. You may put a creature card and/or a land card from among them into your hand.",
    )],
    ..oracle::SLUDGE_TITAN
};
