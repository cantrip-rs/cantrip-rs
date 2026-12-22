use cantrip_api::*;
use cantrip_mechanics::{shuffle_hands_and_graveyards_in_and_draw_seven, targets};
use cantrip_oracle as oracle;

/// "Put target spell or nonland permanent into its owner's library second from the top." (CR 401.7): the object goes
/// second from the top of its owner's library, nothing if it is no longer a legal target (CR 608.2b).
fn commit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_into_library(&[object], LibraryPlace::FromTop(1));
    Ok(())
}

pub static COMMIT: CardDef = CardDef { spell: spell(&[targets::SPELL_OR_NONLAND_PERMANENT], commit), ..oracle::COMMIT };

/// "Each player shuffles their hand and graveyard into their library, then draws seven cards." (CR 101.4, 701.24a, 121.1).
fn memory(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    shuffle_hands_and_graveyards_in_and_draw_seven(g, &players);
    Ok(())
}

pub static MEMORY: CardDef = CardDef { spell: spell(&[], memory), ..oracle::MEMORY };

pub static CARD: CardDef = CardDef { split: Some((&COMMIT, &MEMORY)), ..oracle::COMMIT_MEMORY };
pub static EXTRA: &[&CardDef] = &[&COMMIT, &MEMORY];
