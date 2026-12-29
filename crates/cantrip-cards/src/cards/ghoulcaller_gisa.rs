use cantrip_api::*;
use cantrip_mechanics::{targets::filters, tokens};
use cantrip_oracle as oracle;

/// "Create X 2/2 black Zombie creature tokens, where X is the sacrificed creature's power." (CR 608.2h, 701.21a, 107.1b): the
/// power as the creature last existed on the battlefield; a negative one makes none.
fn zombies_for_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = g.cost_objects(item).first().map_or(0, |&creature| g.chars(creature).power.unwrap_or(0));
    tokens::create(g, item.controller, &tokens::ZOMBIE, u32::try_from(power).unwrap_or(0))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}, {T}").and(sacrifice(1, filters::another_creature)),
        zombies_for_its_power,
        "{B}, {T}, Sacrifice another creature: Create X 2/2 black Zombie creature tokens, where X is the sacrificed creature's power.",
    )],
    ..oracle::GHOULCALLER_GISA
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
