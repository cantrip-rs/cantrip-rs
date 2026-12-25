use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

/// A creature of exactly one color (CR 105.2a). Defiler of Souls is black and red, so it is not one of them.
fn monocolored_creature(chars: &Chars) -> bool {
    chars.is(CardType::Creature) && chars.colors.is_monocolored()
}

/// "At the beginning of each player's upkeep, that player sacrifices a monocolored creature of their choice." (CR 701.21a, 603.2,
/// 105.2a): the player whose upkeep it is (the subject of the trigger) chooses among the monocolored creatures they control, and
/// is not asked when they have one or none.
fn player_sacrifices_a_monocolored_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 1, monocolored_creature)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        player_sacrifices_a_monocolored_creature,
        "At the beginning of each player's upkeep, that player sacrifices a monocolored creature of their choice.",
    )],
    ..oracle::DEFILER_OF_SOULS
};
