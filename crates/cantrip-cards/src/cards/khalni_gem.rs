use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return two lands you control to their owner's hand" (CR 608.2d): the controller chooses two lands they control as the
/// ability resolves, none of them targeted; with fewer than two, as many as there are return (ruling 2009-10-01), with none
/// nothing happens.
fn return_two_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, select::Selection::of(select::as_many_as_can(2), &[select::LAND]).called("land"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, return_two_lands, "When this artifact enters, return two lands you control to their owner's hand."),
        mana_ability(TAP, add_any_color(2), "{T}: Add two mana of any one color."),
    ],
    ..oracle::KHALNI_GEM
};
