use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw two cards. Cast Away Doubt deals 2 damage to each player." One damage event for every player still in the game
/// (CR 120.3), after the draws.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    effects::damage_each_player(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::CAST_AWAY_DOUBT };
