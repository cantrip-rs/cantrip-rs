use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you gain 2 life for each creature you control named Cleric of the Forward Order." (CR 119.3, 608.2c):
/// the name is read through the layers (`chars.name`), and the creature that has the ability counts too if it is still there.
fn gain_2_life_for_each_cleric(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let clerics = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).name == "Cleric of the Forward Order")
        .count() as i32;
    effects::gain_life(g, item, 2 * clerics)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gain_2_life_for_each_cleric,
        "When this creature enters, you gain 2 life for each creature you control named Cleric of the Forward Order.",
    )],
    ..oracle::CLERIC_OF_THE_FORWARD_ORDER
};
