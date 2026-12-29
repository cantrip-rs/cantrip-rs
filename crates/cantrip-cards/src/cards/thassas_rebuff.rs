use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, devotion::devotion, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {X}, where X is your devotion to blue" (CR 118.12a, 107.3): X is counted as the
/// spell resolves, from the Rebuff's controller's permanents. The payment is that much generic mana, asked even when X is 0 (CR 118.5).
fn counter_unless_its_controller_pays_your_devotion_to_blue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = devotion(g, item.controller, g.words(item.object).color(Color::Blue));
    counter_unless_pays(g, item, 0, generic(x))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_unless_its_controller_pays_your_devotion_to_blue),
    ..oracle::THASSAS_REBUFF
};
