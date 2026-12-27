use cantrip_api::*;
use cantrip_mechanics::{effects, poison};
use cantrip_oracle as oracle;

/// "You draw two cards and you lose 2 life. Each opponent gets a poison counter." (CR 121.1, 119.3, 122.1f): two sentences,
/// followed in order (CR 608.2c).
fn draw_and_poison(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_two_cards_and_lose_2_life(g, item)?;
    g.end_sentence();
    poison::each_opponent_gets(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_and_poison), ..oracle::INFECTIOUS_INQUIRY };
