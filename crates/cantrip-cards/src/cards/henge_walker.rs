use cantrip_api::*;
use cantrip_mechanics::spent;
use cantrip_oracle as oracle;

/// "Adamant — If at least three mana of the same color was spent to cast this spell, this creature enters with a +1/+1 counter on it."
/// (CR 207.2c, 614.1c, 122.6): three of one color, any color (`spent::three_of_one_color`).
fn enters_with_a_counter_for_three_of_one_color(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    if spent::three_of_one_color(g, entering.object) {
        entering.counters[CounterKind::PlusOne as usize] += 1;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { enters: Some(enters_with_a_counter_for_three_of_one_color), ..oracle::HENGE_WALKER };
