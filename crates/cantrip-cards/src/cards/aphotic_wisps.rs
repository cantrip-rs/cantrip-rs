use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature becomes black and gains fear until end of turn. Draw a card." (CR 105.3, 613.1e, 702.36, 121.1): black
/// is its only color while this lasts; the color word is read through this spell's text (CR 612.2).
fn blacken_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let black = g.words(item.object).colors(ColorSet::of(Color::Black));
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::SetColors(black), Duration::EndOfTurn);
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Fear])), Duration::EndOfTurn);
    });
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], blacken_and_draw), ..oracle::APHOTIC_WISPS };
