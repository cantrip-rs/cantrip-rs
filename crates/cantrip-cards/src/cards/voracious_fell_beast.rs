use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices_choices, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent sacrifices a creature of their choice. Create a Food token for each creature sacrificed
/// this way" (CR 701.21a, 111.10b): the Foods are made together, one for each creature an opponent really sacrificed.
fn sacrifice_a_creature_then_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = each_opponent_sacrifices_choices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))?;
    if !sacrificed.is_empty() {
        tokens::create(g, item.controller, &tokens::FOOD, sacrificed.len() as u32)?;
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        sacrifice_a_creature_then_food,
        "When this creature enters, each opponent sacrifices a creature of their choice. Create a Food token for each creature sacrificed this way. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
    )],
    ..oracle::VORACIOUS_FELL_BEAST
};
