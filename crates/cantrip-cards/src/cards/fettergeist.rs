use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice this creature unless you pay {1} for each other creature you control" (CR 118.12a, 608.2c): the creatures are counted as
/// the ability resolves. With none, the payment is {0}, which the player still chooses to pay (CR 118.5).
fn sacrifice_unless_pay_one_for_each_other_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others = g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).count() as u32;
    effects::sacrifice_this_unless_pay(g, item, Cost::mana(generic(others)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_unless_pay_one_for_each_other_creature,
        "At the beginning of your upkeep, sacrifice this creature unless you pay {1} for each other creature you control.",
    )],
    ..oracle::FETTERGEIST
};
