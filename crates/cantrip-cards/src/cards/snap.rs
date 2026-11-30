use cantrip_api::*;
use cantrip_mechanics::{targets, untap};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Untap up to two lands." The lands are chosen as the spell resolves, not
/// targeted (official ruling 2022-12-08): any lands on the battlefield, tapped or not, an opponent's too. A spell whose only
/// target has become illegal does nothing at all (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.return_to_hand(&[creature]);
    g.end_sentence();
    untap::up_to_lands(g, item.object, item.controller, 2)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::SNAP };
