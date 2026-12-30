use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of each player's first main phase, that player adds {G}{G}" (CR 106.4): the player whose first main
/// phase it is adds the mana, whoever controls this creature. It does not trigger from a mana ability, so it is no mana ability itself
/// and uses the stack (CR 605.1b).
fn that_player_adds_gg(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(who) = item.subject else { return Ok(()) };
    g.add_mana(who, Mana::G, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::EACH_PLAYERS_FIRST_MAIN_PHASE, that_player_adds_gg, "At the beginning of each player's first main phase, that player adds {G}{G}.").produces_mana()],
    ..oracle::MAGUS_OF_THE_VINEYARD
};
