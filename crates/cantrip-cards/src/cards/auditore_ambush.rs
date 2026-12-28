use cantrip_api::*;
use cantrip_mechanics::library::search_zone_and_or_library_to_hand;
use cantrip_mechanics::{effects, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Target player searches their library and/or graveyard for a card named Ezio, Blade of Vengeance, reveals it, and puts it into their hand.
/// If they search their library this way, they shuffle." (CR 701.23, 701.24): the mandatory form, run for the target player, who answers
/// the question. That mode does nothing if its target is no longer legal (CR 608.2b).
fn ezio_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let (_, ask, rule) = named_card_search!("Ezio, Blade of Vengeance");
    search_zone_and_or_library_to_hand(g, player, item.object, &[Zone::graveyard(player)], ask, rule)
}

/// "Choose one or both — • Return target creature to its owner's hand. • Target player searches ..." (CR 700.2): the modes are chosen as the
/// spell is cast, each with its own target, and the chosen modes resolve in printed order.
static MODAL: ModalDef = modes(&[
    mode(effects::return_first_target_to_hand, "Return target creature to its owner's hand.").targets(&[targets::CREATURE]),
    mode(
        ezio_search,
        "Target player searches their library and/or graveyard for a card named Ezio, Blade of Vengeance, reveals it, and puts it into their hand. If they search their library this way, they shuffle.",
    )
    .targets(&[targets::PLAYER]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::AUDITORE_AMBUSH };
