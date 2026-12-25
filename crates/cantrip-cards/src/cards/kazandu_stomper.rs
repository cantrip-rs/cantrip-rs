use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return up to two lands you control to their owner's hand" (CR 608.2d): the controller chooses up to two lands they control as
/// the ability resolves, none of them targeted; nothing returns with none.
fn return_up_to_two_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, select::Selection::of(select::up_to(2), &[select::LAND]).called("land"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        return_up_to_two_lands,
        "When this creature enters, return up to two lands you control to their owner's hand.",
    )],
    ..oracle::KAZANDU_STOMPER
};
