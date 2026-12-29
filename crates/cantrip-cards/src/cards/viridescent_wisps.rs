use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature becomes green and gets +1/+0 until end of turn. Draw a card." (CR 105.3, 611.2a): one instruction gives both
/// (CR 608.2c). Green takes the place of every color it had, and the color is a word of the text (CR 612.2). With the only target
/// illegal the spell does not resolve, so nothing is drawn then (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let green = g.words(item.object).colors(ColorSet::of(Color::Green));
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::SetColors(green), Duration::EndOfTurn);
        pump(g, item.object, creature, 1, 0);
    });
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::VIRIDESCENT_WISPS };
