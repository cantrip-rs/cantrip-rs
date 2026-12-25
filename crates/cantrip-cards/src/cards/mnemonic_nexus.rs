use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Each player shuffles their graveyard into their library" (CR 701.24c, 101.4): in turn order from the active player, each
/// player's graveyard goes into their library and it is shuffled. The spell is on the stack, not in a graveyard, so it stays out.
fn effect(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    for player in players {
        library::shuffle_graveyard_into_library(g, player);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::MNEMONIC_NEXUS
};
