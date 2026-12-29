use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature becomes white until end of turn. Tap that creature. Draw a card." (CR 105.3, 701.26a): white takes the place of
/// every color it had, and the color is a word of the text (CR 612.2). With the only target illegal the spell does not resolve,
/// so nothing is drawn then (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let white = g.words(item.object).colors(ColorSet::of(Color::White));
    g.add_effect(item.object, creature, EffectKind::SetColors(white), Duration::EndOfTurn);
    g.end_sentence();
    effects::tap_targets(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::NIVEOUS_WISPS };
