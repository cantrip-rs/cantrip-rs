use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw X cards, then you get half X rad counters, rounded up." (CR 107.3, 121.1, 107.1a, 122.1i) X is the value announced
/// as the spell was cast (CR 107.3a); the draw comes first, then the counters.
fn drink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, item.x)?;
    g.give_rad(item.controller, item.x.div_ceil(2));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], drink),
    ..oracle::CONTAMINATED_DRINK
};
