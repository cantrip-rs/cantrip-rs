use cantrip_api::*;
use cantrip_mechanics::{pump, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a Food token. When you do, ..." (CR 603.12): the reflexive ability triggers only if a Food really
/// was created, once for each, and its target is chosen as it is put on the stack (CR 603.3d).
fn food_then_reflexive(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_and_when_you_do(g, item, &tokens::FOOD, 1)
}

/// "When you do, target creature you control gets +1/+1 until end of turn for each Food you control." (CR 611.2a, 608.2h): the
/// Foods are counted as the reflexive ability resolves, and the target is the one creature chosen when it was put on the stack.
fn pump_for_each_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let foods = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(Subtype::Food)).count() as i32;
    pump(g, item.object, creature, foods, foods);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        food_then_reflexive,
        "When this creature enters, create a Food token. When you do, target creature you control gets +1/+1 until end of turn for each Food you control. (A Food token is an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
    )],
    delayed: &[delayed_trigger(
        pump_for_each_food,
        "When you do, target creature you control gets +1/+1 until end of turn for each Food you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::EASTFARTHING_FARMER
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
