use cantrip_api::*;
use cantrip_mechanics::creature_cards_in_graveyard;
use cantrip_oracle as oracle;

/// "Draw a card for each creature card in your graveyard." (CR 121.1, 608.2h): the creature cards are counted as the spell resolves;
/// tokens are not cards and do not count.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = creature_cards_in_graveyard(g, item.controller) as u32;
    g.draw(item.controller, creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::GRIM_FLOWERING };
