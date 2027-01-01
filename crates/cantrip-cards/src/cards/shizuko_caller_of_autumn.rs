use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "That player adds {G}{G}{G}. Until end of turn, they don't lose this mana as steps and phases end." (CR 106.4, 500.5): the player
/// whose upkeep began, whoever controls Shizuko.
fn that_player_adds_three_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(who) = item.subject {
        g.add_mana_until_end_of_turn(who, Mana::G, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        that_player_adds_three_green,
        "At the beginning of each player's upkeep, that player adds {G}{G}{G}. Until end of turn, they don't lose this mana as steps and phases end.",
    )
    .produces_mana()],
    ..oracle::SHIZUKO_CALLER_OF_AUTUMN
};
