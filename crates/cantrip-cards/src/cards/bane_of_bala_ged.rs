use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

/// "Defending player exiles two permanents they control" (CR 508.5, 608.2d, 406.2): the defending player chooses two of
/// theirs, or takes all they have if they have no more than two (the 2015-08-25 rulings), and they are exiled together.
fn exile_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = g.defending_player(item.object) else { return Ok(()) };
    let mut chosen = g.permanents_of(player);
    if chosen.len() > 2 {
        chosen = choose::select(g, player, item.object, Purpose::Exile, chosen, select::cards(select::exactly(2)))?;
    }
    g.exile_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        exile_two,
        "Whenever this creature attacks, defending player exiles two permanents they control.",
    )],
    ..oracle::BANE_OF_BALA_GED
};
