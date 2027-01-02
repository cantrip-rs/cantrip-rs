use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "That player adds {G}{G}" (CR 106.4): the player whose first main phase began, whoever controls the Vineyard.
fn that_player_adds_two_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(who) = item.subject {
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
    ..oracle::ELADAMRIS_VINEYARD
};
