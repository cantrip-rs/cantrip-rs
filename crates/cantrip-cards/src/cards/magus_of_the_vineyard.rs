use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of each player's first main phase, that player adds {G}{G}." (CR 505.1a, 106.1): mandatory (ruling
/// 2007-05-01). Not a mana ability, since nothing was tapped or added to trigger it (CR 605.1b), so it uses the stack.
fn that_player_adds_two_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(who) = item.subject.player() {
        g.add_mana(who, Mana::G, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_FIRST_MAIN_PHASE,
        that_player_adds_two_green,
        "At the beginning of each player's first main phase, that player adds {G}{G}.",
    )
    .produces_mana()],
    ..oracle::MAGUS_OF_THE_VINEYARD
};
