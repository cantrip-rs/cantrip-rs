use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {X}. You gain X life." (CR 118.12a, 119.3): two instructions, so the life is
/// gained whether or not {X} is paid and whether or not the spell is countered (the ruling), and nothing happens if the target is no
/// longer legal (CR 608.2b).
fn counter_unless_pays_x_then_gain_x_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cantrip_mechanics::counter_unless_pays_x(g, item, 0, item.x)?.is_some() {
        effects::gain_x_life(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_unless_pays_x_then_gain_x_life), ..oracle::OVERRULE };
