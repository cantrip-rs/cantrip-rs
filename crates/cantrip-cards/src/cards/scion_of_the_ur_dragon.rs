use cantrip_api::*;
use cantrip_mechanics::{copy, library, select};
use cantrip_oracle as oracle;

/// "Search your library for a Dragon permanent card and put it into your graveyard. If you do, Scion of the Ur-Dragon becomes a copy
/// of that card until end of turn" (CR 707.2, 608.2c): also of a card exiled instead, as "if you do" asks what the player started to
/// do (CR 118.12). It loses this ability for the turn, but another activation already on the stack still changes it. The player may
/// fail to find a card (CR 701.23b).
fn search_for_a_dragon_to_become(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(select::PERMANENT_CARD).with(select::subtype_card(Subtype::Dragon)).called("Dragon permanent");
    let found = library::find_to_graveyard(g, item.controller, item.object, rule)?;
    if let Some(&card) = found.first() {
        copy::this_becomes_a_copy_of(g, item, card, |copied| copied, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        search_for_a_dragon_to_become,
        "{2}: Search your library for a Dragon permanent card and put it into your graveyard. If you do, Scion of the Ur-Dragon becomes a copy of that card until end of turn. Then shuffle.",
    )],
    ..oracle::SCION_OF_THE_UR_DRAGON
};
