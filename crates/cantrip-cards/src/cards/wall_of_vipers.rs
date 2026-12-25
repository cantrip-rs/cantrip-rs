use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Destroy this creature and target creature it's blocking" (CR 701.8): this creature is destroyed whatever its target does,
/// and the blocked creature is destroyed only if it is still a legal target (CR 608.2b), all together (CR 101.4).
fn destroy_this_and_the_creature_it_blocks(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut doomed = vec![item.object];
    doomed.extend(targets::object(g, item, 0));
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}"), destroy_this_and_the_creature_it_blocks, "{3}: Destroy this creature and target creature it's blocking. Any player may activate this ability.")
        .targets(&[targets::CREATURE_IT_IS_BLOCKING])
        .any_player_may_activate()],
    ..oracle::WALL_OF_VIPERS
};
