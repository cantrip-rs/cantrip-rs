use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You may return another permanent you control to its owner's hand" (CR 603.6a, 608.2d). Flash is in the characteristics.
fn may_return_another_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_return_one_you_control_to_hand(g, item, |_, id| id != item.object).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, may_return_another_permanent, "When Ambrosia Whiteheart enters, you may return another permanent you control to its owner's hand."),
        triggered(
            triggers::LANDFALL,
            effects::this_gets::<1, 0>,
            "Landfall \u{2014} Whenever a land you control enters, Ambrosia Whiteheart gets +1/+0 until end of turn.",
        ),
    ],
    ..oracle::AMBROSIA_WHITEHEART
};
