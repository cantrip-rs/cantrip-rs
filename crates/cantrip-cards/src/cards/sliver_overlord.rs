use cantrip_api::*;
use cantrip_mechanics::{effects, library::find_to_hand, select, targets};
use cantrip_oracle as oracle;

/// "a Sliver card": any card with the Sliver creature type, a changeling included (CR 205.3m, 702.73a).
const SLIVER_CARD: select::Selection =
    select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Sliver)]).called("Sliver");

/// "{3}: Search your library for a Sliver card, reveal that card, put it into your hand, then shuffle." (CR 701.23): a search
/// whose library holds no Sliver card finds nothing, and nothing is put into the hand.
fn search_for_a_sliver_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_hand(g, item.controller, item.object, SLIVER_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}"),
            search_for_a_sliver_card,
            "{3}: Search your library for a Sliver card, reveal that card, put it into your hand, then shuffle.",
        ),
        ability(
            cost("{3}"),
            effects::gain_control_of_target,
            "{3}: Gain control of target Sliver. (This effect lasts indefinitely.)",
        )
        .targets(&[targets::SLIVER]),
    ],
    ..oracle::SLIVER_OVERLORD
};
