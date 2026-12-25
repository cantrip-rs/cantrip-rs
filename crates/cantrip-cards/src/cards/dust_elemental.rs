use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return three creatures you control to their owner's hand" (CR 608.2d): the controller chooses three creatures they control as
/// the ability resolves, the ability's own source among them, or all they control if they have fewer than three.
fn return_three_creatures_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, select::creature_permanents(select::as_many_as_can(3)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        return_three_creatures_you_control,
        "When this creature enters, return three creatures you control to their owner's hand.",
    )],
    keywords: Keywords::of(&[Keyword::Flash, Keyword::Flying, Keyword::Fear]),
    ..oracle::DUST_ELEMENTAL
};
