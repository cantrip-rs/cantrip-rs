use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics::you_control_a};
use cantrip_oracle as oracle;

/// "Creatures you control get +1/+1 until end of turn." (CR 613.4c), then "If you control a Kithkin, draw a card." (CR 608.2c: the check
/// is made as the spell resolves).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_get::<1, 1>(g, item)?;
    g.end_sentence();
    if you_control_a::<{ lands::sub(Subtype::Kithkin) }>(g, &g.item_asker(item, item.controller)) {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SURGE_OF_THOUGHTWEFT };
