use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap up to two target creatures. Draw a card." (CR 115.6, 701.26a, 121.1): none, one or two, those still legal tapped together; cast
/// with no target at all it still draws, but with every target it chose illegal it does not resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(0, 2)], effect), ..oracle::REPEL_THE_DARKNESS };
