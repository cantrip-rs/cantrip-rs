use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, epic, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 green Snake creature token for each card in your hand." (CR 608.2h: the cards as this resolves, a copy's as the copy
/// does.) Then epic (CR 702.50a).
fn snakes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = cards_in_hand(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::SNAKE_1_1, cards)?;
    epic::epic(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::SNAKE_1_1];

pub static CARD: CardDef = CardDef { spell: spell(&[], snakes), delayed: &[epic::TRIGGER], ..oracle::ENDLESS_SWARM };
