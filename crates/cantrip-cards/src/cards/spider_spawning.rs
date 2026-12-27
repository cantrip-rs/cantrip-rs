use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, flashback, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/2 green Spider creature token with reach for each creature card in your graveyard" (CR 111.1): one per such card as it resolves.
fn spider_for_each_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = creature_cards_in_graveyard(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::SPIDER_1_2, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], spider_for_each_creature_card),
    ways: &[flashback::way(cost("{6}{B}"), "Flashback {6}{B}")],
    ..oracle::SPIDER_SPAWNING
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIDER_1_2];
