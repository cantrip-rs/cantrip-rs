use cantrip_api::*;
use cantrip_mechanics::{casualty, effects, targets};
use cantrip_oracle as oracle;

/// "Tap target creature. It doesn't untap during its controller's next untap step. Draw a card." (CR 701.26a, 502.3, 611.2a, 121.1):
/// the creature is tapped, the no-untap lasts through its controller's next untap step, then the card is drawn. The spell has no
/// effect when its target is gone as it resolves (CR 608.2b), so the draw does not happen then either.
fn tap_it_doesnt_untap_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_and_keep_tapped(g, item)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], tap_it_doesnt_untap_then_draw),
    optional_cost: Some(casualty::optional::<1>()),
    labels: &["Cast without casualty", "Casualty 1: sacrifice a creature with power 1 or greater"],
    abilities: &[casualty::trigger("Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When you do, copy this spell and you may choose a new target for the copy.)")],
    ..oracle::ROOFTOP_NUISANCE
};
