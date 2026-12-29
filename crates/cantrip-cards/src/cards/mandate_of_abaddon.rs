use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Choose target creature you control. Destroy all creatures with power less than that creature's power." (CR 608.2b, 608.2h, 701.8a):
/// its power as the spell resolves, below zero too, compared with every creature's, yours included. With the target illegal the
/// spell doesn't resolve and nothing is destroyed.
fn destroy_all_weaker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(chosen) = targets::object(g, item, 0) else { return Ok(()) };
    let power = targets::power_or_last_known(g, chosen);
    let weaker: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).power.unwrap_or(0) < power)
        .collect();
    g.destroy_all(&weaker);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], destroy_all_weaker), ..oracle::MANDATE_OF_ABADDON };
