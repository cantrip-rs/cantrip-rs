use cantrip_api::*;
use cantrip_mechanics::{sacrifice_one_of, triggers};
use cantrip_oracle as oracle;

/// "Defending player sacrifices a creature with the least power among creatures they control" (CR 701.21a, 208.1): the
/// defending player's creatures tied for the least power are the ones they may choose from (CR 101.4). A creature whose
/// power is not a number is not one to count (CR 208.3), and with no such creature nothing is sacrificed.
fn defending_player_sacrifices_a_least_power_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    let mine: Vec<(ObjectId, i32)> = g
        .permanents_of(defending)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .filter_map(|id| g.chars(id).power.map(|p| (id, p)))
        .collect();
    let Some(least) = mine.iter().map(|&(_, p)| p).min() else { return Ok(()) };
    let eligible: Vec<ObjectId> = mine.iter().filter(|&&(_, p)| p == least).map(|&(id, _)| id).collect();
    sacrifice_one_of(g, defending, item.object, 1, eligible)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        defending_player_sacrifices_a_least_power_creature,
        "Whenever Witch-king attacks, defending player sacrifices a creature with the least power among creatures they control.",
    )],
    ..oracle::WITCH_KING_BRINGER_OF_RUIN
};
