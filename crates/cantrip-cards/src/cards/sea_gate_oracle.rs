use cantrip_api::*;
use cantrip_mechanics::{library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, look at the top two cards of your library. Put one of them into your hand and the other on the bottom
/// of your library." (CR 701.20e, 401.4): `library::look_at_top_two_take_one_other_on_bottom` for the controller's own library; one
/// card is taken, not optionally, and the other goes to the bottom.
fn look_at_two_take_one_other_on_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_two_take_one_other_on_bottom(g, item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_at_two_take_one_other_on_bottom,
        "When this creature enters, look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library.",
    )],
    ..oracle::SEA_GATE_ORACLE
};
