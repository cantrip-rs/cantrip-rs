use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy each creature with the same mana value as the sacrificed creature" (CR 202.3, 608.2h): the mana value the creature
/// sacrificed for the cost had as it last existed on the battlefield. Every such creature is destroyed at once, whoever controls it.
fn destroy_each_with_the_same_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&sacrificed) = g.cost_objects(item).first() else { return Ok(()) };
    let value = g.mana_value(sacrificed);
    effects::destroy_creatures_with_mana_value_between(g, value, value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(sacrifice(1, targets::filters::creature)),
        destroy_each_with_the_same_mana_value,
        "{B}, Sacrifice a creature: Destroy each creature with the same mana value as the sacrificed creature.",
    )],
    ..oracle::SANGUINE_PRAETOR
};
