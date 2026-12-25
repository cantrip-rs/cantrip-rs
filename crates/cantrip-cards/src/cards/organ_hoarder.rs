use cantrip_api::*;
use cantrip_mechanics::{library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, look at the top three cards of your library, then put one of them into your hand and the rest into
/// your graveyard." (CR 701.20e, 400.3): `library::look_at_top_take_one_rest_to_graveyard` for the controller's own library; the
/// card taken is not optional and the rest go together to the graveyard in the order the controller arranges them (CR 404.3).
fn look_at_three_take_one_rest_to_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_at_three_take_one_rest_to_graveyard,
        "When this creature enters, look at the top three cards of your library, then put one of them into your hand and the rest into your graveyard.",
    )],
    ..oracle::ORGAN_HOARDER
};
