use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, each player creates a Treasure token." (CR 508.3a, 111.1, 101.4): the attack is the trigger,
/// and every player in turn order starting with the active player makes one Treasure under their own control.
fn each_player_creates_a_treasure(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    tokens::each_player_creates(g, &tokens::TREASURE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        each_player_creates_a_treasure,
        "Whenever this creature attacks, each player creates a Treasure token.",
    )],
    ..oracle::MARCHING_DUODRONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
