use cantrip_api::*;
use cantrip_mechanics::exchange;
use cantrip_oracle as oracle;

/// "{T}: Exchange your life total with this creature's toughness." (CR 701.12g): the shared exchange does nothing if this
/// is no longer on the battlefield, phased out, or no creature (CR 701.12a, 702.26b, 208.3).
fn exchange_life_with_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exchange::life_total_with_value(g, item.controller, item.object, exchange::Stat::Toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        exchange_life_with_toughness,
        "{T}: Exchange your life total with this creature's toughness.",
    )],
    ..oracle::TREE_OF_REDEMPTION
};
