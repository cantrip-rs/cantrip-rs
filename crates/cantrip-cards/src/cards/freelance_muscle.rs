use cantrip_api::*;
use cantrip_mechanics::{pump, triggers::THIS_ATTACKS_OR_BLOCKS};
use cantrip_oracle as oracle;

/// "The greatest power and/or toughness among other creatures you control" (CR 208.1): the greater of the greatest power and the
/// greatest toughness among the creatures you control other than this one, read as the trigger resolves (CR 608.2h); with none the
/// value is 0, and a negative one is 0 (CR 107.1b).
fn greatest_power_or_toughness_among_other_creatures(q: &dyn Query, source: ObjectId, player: PlayerId) -> i32 {
    q.permanents_of(player)
        .into_iter()
        .filter(|&id| id != source && q.chars(id).is(CardType::Creature))
        .flat_map(|id| {
            let c = q.chars(id);
            [c.power, c.toughness]
        })
        .flatten()
        .max()
        .unwrap_or(0)
        .max(0)
}

/// "Whenever this creature attacks or blocks, it gets +X/+X until end of turn, where X is the greatest power and/or toughness among
/// other creatures you control" (CR 608.2h): X is counted on resolution.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = greatest_power_or_toughness_among_other_creatures(g, item.object, item.controller);
    pump(g, item.object, item.object, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS_OR_BLOCKS,
        grow,
        "Whenever this creature attacks or blocks, it gets +X/+X until end of turn, where X is the greatest power and/or toughness among other creatures you control.",
    )],
    ..oracle::FREELANCE_MUSCLE
};
