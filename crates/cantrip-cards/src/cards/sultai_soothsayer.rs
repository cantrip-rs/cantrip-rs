use cantrip_api::*;
use cantrip_mechanics::{library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, look at the top four cards of your library. Put one of them into your hand and the rest into your
/// graveyard." (CR 701.20e, 400.3): `library::look_at_top_take_one_rest_to_graveyard` for four cards of the controller's own library;
/// one is taken, not optionally, and the rest go together to the graveyard in the order the controller arranges them (CR 404.3).
fn look_at_four_take_one_rest_to_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 4)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_at_four_take_one_rest_to_graveyard,
        "When this creature enters, look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard.",
    )],
    ..oracle::SULTAI_SOOTHSAYER
};
