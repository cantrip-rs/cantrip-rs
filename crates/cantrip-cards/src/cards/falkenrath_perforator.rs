use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "It deals 1 damage to defending player" (CR 508.5): the player the creature's attack is against, dealt as the trigger resolves.
fn ping_defending_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = g.defending_player(item.object) {
        g.damage(item.object, Target::Player(player), 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        ping_defending_player,
        "Whenever this creature attacks, it deals 1 damage to defending player.",
    )],
    ..oracle::FALKENRATH_PERFORATOR
};
