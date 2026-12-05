use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player mills cards equal to the sacrificed creature's power" (CR 701.17a, 608.2h): the power the creature this
/// activation's cost sacrificed (`Query::cost_objects`) had as it last existed on the battlefield, pumps and counters included
/// (the ruling); a negative power mills nothing (CR 107.1b). A library with fewer cards is milled whole (CR 701.17b). Nothing
/// when the target is no longer a legal one (CR 608.2b).
fn target_player_mills_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let power = g.cost_objects(item).first().and_then(|&creature| g.chars(creature).power).unwrap_or(0).max(0) as u32;
    g.mill(player, power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::creature),
        target_player_mills_its_power,
        "Sacrifice a creature: Target player mills cards equal to the sacrificed creature's power.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::ALTAR_OF_DEMENTIA
};
