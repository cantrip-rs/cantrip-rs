use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Rejuvenation — When this creature dies, exile it. If you do, exile the top card of your library. Until the end of your next
/// turn, you may play one of those cards." (CR 603.10a, 400.7e, 406, 607.2a, 611.2a, 305.1): the card it became in the graveyard,
/// if it is still there, is exiled and linked to the Flameskull; nothing more happens when it is not (the "if you do"). The top
/// card of the library is exiled with it, and both may be played until the end of the controller's next turn. The permission
/// is for one of them (`allow_play_exiled_with` with `one`): the first card played uses it up, so the other can't be played (the
/// reminder text). A land among them is played under the land-play rules.
fn rejuvenation(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let controller = item.controller;
    let linked = g.linked(item);
    let it = g.found_all_after_move(item.object);
    if g.exile_with(&it, linked, false).is_empty() {
        return Ok(());
    }
    let top = top_of_library(g, controller, 1);
    g.exile_with(&top, linked, false);
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST };
    g.allow_play_exiled_with(linked, controller, grant, true);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CantBlock]),
    abilities: &[triggered(
        triggers::THIS_DIES,
        rejuvenation,
        "Rejuvenation — When this creature dies, exile it. If you do, exile the top card of your library. Until the end of your next turn, you may play one of those cards. (If you cast Flameskull this way, you can't play the other card, and vice versa.)",
    )],
    ..oracle::FLAMESKULL
};
