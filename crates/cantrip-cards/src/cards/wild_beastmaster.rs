use cantrip_api::*;
use cantrip_mechanics::{pump, targets, triggers};
use cantrip_oracle as oracle;

/// Each other creature this player controls gets +X/+X, where X is this creature's power as the ability resolves, or its last
/// known power if it has left the battlefield (CR 608.2h).
/// A negative power counts as 0. The creatures are those on the battlefield at resolution; the source is not one of them.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::power_or_last_known(g, item.object).max(0);
    let others: Vec<ObjectId> = g.permanents_of(item.controller).into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature))
        .collect();
    instruction(g, |g| {
        for &id in &others {
            pump(g, item.object, id, x, x);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow,
        "Whenever this creature attacks, each other creature you control gets +X/+X until end of turn, where X is this creature's power.",
    )],
    ..oracle::WILD_BEASTMASTER
};
