use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Draw a card." (CR 121.1), then "Master the Way deals damage to any target equal to the number of cards in your hand." (CR 120.3,
/// 608.2h): the card drawn counts. Nothing happens, and nothing is drawn, when the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    g.end_sentence();
    let cards = cards_in_hand(g, item.controller) as u32;
    damage_target(g, item, 0, cards);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], effect), ..oracle::MASTER_THE_WAY };
