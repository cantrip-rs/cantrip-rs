use cantrip_api::*;
use cantrip_mechanics::combat::tap_any_number_you_control;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap any number of untapped creatures you control. You gain 4 life for each creature tapped this way." (CR 701.26a, 119.3):
/// you gain 4 life for each creature that became tapped as the spell resolved; tapping none gains nothing.
fn tap_any_number_of_creatures_then_gain_4_life_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped = tap_any_number_you_control(g, item, targets::filters::creature)?;
    g.end_sentence();
    effects::gain_life(g, item, 4 * tapped as i32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tap_any_number_of_creatures_then_gain_4_life_each),
    ..oracle::MARSHALING_THE_TROOPS
};
