use cantrip_api::*;
use cantrip_mechanics::{effects, haste_until_end_of_turn, targets};
use cantrip_oracle as oracle;

/// "Target creature becomes red and gains haste until end of turn. Draw a card." (CR 611.2a, 105.3, 613.1e): red in place of
/// every color it had, "red" read through this spell's words (CR 612.2). One instruction (CR 608.2c), then the draw.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let red = g.words(item.object).colors(ColorSet::of(Color::Red));
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::SetColors(red), Duration::EndOfTurn);
        haste_until_end_of_turn(g, item.object, creature);
    });
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::CRIMSON_WISPS };
