use cantrip_api::*;
use cantrip_mechanics::fight;
use cantrip_mechanics::lands;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle" (CR 701.23): the card may
/// be left unfound (CR 701.23b), and the library is shuffled either way.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_hand(g, item.controller, item.object)
}

static MODAL: ModalDef = modes(&[
    mode(search, "Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    mode(fight::first_target_fights_second, "Target creature you control fights target creature you don't control.")
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::BUSHWHACK };
