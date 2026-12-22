use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics::you_control_a, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Draw a card." (CR 400.3, 121.1). A spell whose only target has become illegal does
/// nothing at all (CR 608.2b), so there is no draw then; otherwise the draw follows the bounce.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.return_to_hand(&[creature]);
    effects::draw(g, item, 1)
}

/// "This spell has flash as long as you control a Merfolk" (CR 702.8a): asked as the casting begins, like Bard's Company's
/// Human check; an opponent's Merfolk does not count.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    flash_if: Some(you_control_a::<{ lands::sub(Subtype::Merfolk) }>),
    ..oracle::CRASHING_TIDE
};
