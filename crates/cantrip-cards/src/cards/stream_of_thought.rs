use cantrip_api::*;
use cantrip_mechanics::{choose, library, replicate, select, targets};
use cantrip_oracle as oracle;

/// "Target player mills four cards. You shuffle up to four cards from your graveyard into your library" (CR 701.17, 701.24a):
/// the mill is for the target, then the choice of up to four cards is made as the spell resolves, not targeted (CR 608.2d).
/// Nothing is asked when the graveyard is empty. The library is shuffled even when no card is chosen (CR 701.24d). Replicate {2}{U}{U} (CR 702.56a, 707.10c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.mill(player, 4);
    g.end_sentence();
    let you = item.controller;
    let mut graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    graveyard.reverse();
    let chosen = if graveyard.is_empty() { Vec::new() } else { choose::select(g, you, item.object, Purpose::PutOnLibrary, graveyard, select::cards(select::up_to(4)))? };
    library::shuffle_cards_into_library(g, you, &chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    kicker: multikicker(mana("{2}{U}{U}")),
    abilities: &[replicate::trigger("Replicate {2}{U}{U} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::STREAM_OF_THOUGHT
};
