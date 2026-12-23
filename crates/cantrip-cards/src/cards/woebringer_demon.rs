use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each player's upkeep, that player sacrifices a creature of their choice. If the player can't, sacrifice
/// this creature." (CR 701.21a, 603.2): the player whose upkeep it is (the subject of the trigger) chooses among the creatures
/// they control, and is not asked when they have one. When they control no creature they sacrifice nothing, and this creature
/// is sacrificed by its controller instead (CR 701.21a).
fn player_sacrifices_a_creature_or_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let sacrificed = sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature))?;
    if sacrificed.is_empty() {
        effects::sacrifice_self(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        player_sacrifices_a_creature_or_this,
        "At the beginning of each player's upkeep, that player sacrifices a creature of their choice. If the player can't, sacrifice this creature.",
    )],
    ..oracle::WOEBRINGER_DEMON
};
