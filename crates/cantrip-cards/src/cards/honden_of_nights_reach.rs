use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent discards a card for each Shrine you control" (CR 701.9a, 608.2b, 608.2h): the Shrines counted as the
/// ability resolves, the opponent choosing that many at once, all they have if fewer; Shrine is a word of the text (CR 612).
fn discard_a_card_for_each_shrine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let shrines = permanents_with_subtype_you_control(g, item.controller, shrine) as u32;
    discard_chosen(g, player, item.object, shrines)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        discard_a_card_for_each_shrine,
        "At the beginning of your upkeep, target opponent discards a card for each Shrine you control.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::HONDEN_OF_NIGHTS_REACH
};
