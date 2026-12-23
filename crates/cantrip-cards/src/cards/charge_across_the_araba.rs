use cantrip_api::*;
use cantrip_mechanics::{effects, sweep};
use cantrip_oracle as oracle;

/// "Sweep — Return any number of Plains you control to their owner's hand." (CR 608.2d): the lands are chosen as it resolves, and
/// "Creatures you control get +1/+1 until end of turn for each Plains returned this way." (CR 611.2a): the number really returned,
/// zero included, is the bonus to each creature.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let plains = g.words(item.object).subtype(Subtype::Plains);
    let returned = sweep::return_any_number_of_lands_you_control(g, item, plains, "Plains")?;
    effects::pump_creatures_you_control(g, item, returned as i32, returned as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::CHARGE_ACROSS_THE_ARABA };
