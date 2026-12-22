use cantrip_api::*;
use cantrip_mechanics::{hand, pump, targets};
use cantrip_oracle as oracle;

/// "Reveal any number of black cards in your hand. Target creature gets -X/-X until end of turn, where X is the number of cards
/// revealed this way." (CR 608.2c, 611.2a)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = hand::reveal_any_number_of_color(g, item, Color::Black)?;
    g.end_sentence();
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::SCENT_OF_NIGHTSHADE
};
