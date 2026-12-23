use cantrip_api::*;
use cantrip_mechanics::{pump, sweep, targets};
use cantrip_oracle as oracle;

/// "Sweep — Return any number of Plains you control to their owner's hand." (CR 608.2d), then "Target creature gets +1/+1 until
/// end of turn for each Plains returned this way." (CR 611.2a): the target is chosen as the spell is cast, and it gets the number
/// really returned, nothing if zero or if it is no longer legal as the spell resolves (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let plains = g.words(item.object).subtype(Subtype::Plains);
    let returned = sweep::return_any_number_of_lands_you_control(g, item, plains, "Plains")?;
    if let Some(creature) = targets::object(g, item, 0) {
        pump(g, item.object, creature, returned as i32, returned as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::PLOW_THROUGH_REITO };
