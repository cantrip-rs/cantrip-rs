use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Return target land card from your graveyard to the battlefield tapped" (CR 400.7, 608.2b): the land card, if still in the
/// graveyard, comes back tapped under its owner's control.
fn return_land_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::return_target_land_card_from_graveyard_tapped(g, item, 0)
}

/// Modes (CR 700.2): "You may put a land card from your hand onto the battlefield tapped." is the land-from-hand mode; the other is
/// the graveyard mode. Neither is playing a land (CR 305.4).
static MODES: ModalDef = modes(&[
    mode(effects::may_put_a_land_from_hand_tapped, "You may put a land card from your hand onto the battlefield tapped."),
    mode(return_land_tapped, "Return target land card from your graveyard to the battlefield tapped.")
        .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD]),
]).choose(1, 1);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_BECOMES_TAPPED,
        &MODES,
        "Whenever this creature becomes tapped, choose one — • You may put a land card from your hand onto the battlefield tapped. • Return target land card from your graveyard to the battlefield tapped.",
    )],
    ..oracle::SCARETILLER
};
