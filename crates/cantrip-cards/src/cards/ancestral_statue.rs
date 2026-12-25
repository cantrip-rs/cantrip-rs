use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return a nonland permanent you control to its owner's hand" (CR 608.2d): the controller chooses a nonland permanent they control
/// as the ability resolves, the ability's own source among them; nothing returns with none.
fn return_a_nonland_permanent_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, select::Selection::of(select::exactly(1), &[select::NONLAND]).called("nonland permanent"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        return_a_nonland_permanent_you_control,
        "When this creature enters, return a nonland permanent you control to its owner's hand.",
    )],
    ..oracle::ANCESTRAL_STATUE
};
