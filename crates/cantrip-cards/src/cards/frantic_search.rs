use cantrip_api::*;
use cantrip_mechanics::untap;
use cantrip_mechanics::discard_chosen;
use cantrip_oracle as oracle;

/// Draw two cards, then discard two cards, then untap up to three lands. The lands are chosen as the spell resolves, not
/// targeted: any lands on the battlefield, tapped or not; nothing is asked when there are none.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    discard_chosen(g, item.controller, item.object, 2)?;
    untap::up_to_lands(g, item.object, item.controller, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::FRANTIC_SEARCH };
