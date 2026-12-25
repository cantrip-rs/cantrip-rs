use cantrip_api::*;
use cantrip_mechanics::{effects, library::look_at_top_put_back_in_any_order, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, look at the top four cards of your library, then put them back in any order." (CR 401.4):
/// the player chooses the order, no shuffle.
fn look_at_top_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top_put_back_in_any_order(g, item.controller, item.controller, item.object, 4)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            look_at_top_four,
            "When this creature enters, look at the top four cards of your library, then put them back in any order.",
        ),
        ability(cost("{4}{U}"), effects::return_this_to_hand, "{4}{U}: Return this creature to its owner's hand."),
    ],
    ..oracle::CRYSTAL_SEER
};
