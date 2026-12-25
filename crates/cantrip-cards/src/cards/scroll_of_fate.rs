use cantrip_api::*;
use cantrip_mechanics::{choose, manifest, select};
use cantrip_oracle as oracle;

/// "Manifest a card from your hand" (CR 701.40a): any card its controller chooses there; with an empty hand there is none.
fn manifest_a_card_from_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, hand, select::cards(select::exactly(1)))?;
    manifest::manifest_cards(g, item.controller, &chosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, manifest_a_card_from_your_hand, "{T}: Manifest a card from your hand.")],
    ..oracle::SCROLL_OF_FATE
};
