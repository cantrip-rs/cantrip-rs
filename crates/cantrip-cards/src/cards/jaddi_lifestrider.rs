use cantrip_api::*;
use cantrip_mechanics::combat::tap_any_number_you_control;
use cantrip_mechanics::{effects, targets::filters, triggers};
use cantrip_oracle as oracle;

/// "You may tap any number of untapped creatures you control. You gain 2 life for each creature tapped this way." (CR 701.26a,
/// 119.3): this creature may be among them (it needs no {T} to be tapped by an effect).
fn may_tap_any_number_of_creatures_gain_two_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped = tap_any_number_you_control(g, item, filters::creature)?;
    effects::gain_life(g, item, 2 * tapped as i32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_tap_any_number_of_creatures_gain_two_each,
        "When this creature enters, you may tap any number of untapped creatures you control. You gain 2 life for each creature tapped this way.",
    )],
    ..oracle::JADDI_LIFESTRIDER
};
