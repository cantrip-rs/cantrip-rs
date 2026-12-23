use cantrip_api::*;
use cantrip_mechanics::{attach, goad, triggers};
use cantrip_oracle as oracle;

/// "Goad each creature your opponents control that's enchanted by an Aura you control. Put a +1/+1 counter on Kaima for each creature
/// goaded this way." (CR 701.15a, 303.4b): the creatures are counted as the ability resolves, whatever becomes of them after. One you
/// goad already is counted too: the instruction reached it, though it changed nothing (CR 701.15d).
fn goad_each_enchanted_by_your_auras_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.controller(id) != you && g.chars(id).is(CardType::Creature) && attach::enchanted_by_an_aura_you_control(g, you, id))
        .collect();
    goad::goad_each(g, item, &creatures);
    g.add_counters(item.object, CounterKind::PlusOne, creatures.len() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        goad_each_enchanted_by_your_auras_and_grow,
        "At the beginning of your end step, goad each creature your opponents control that's enchanted by an Aura you control. Put a +1/+1 counter on Kaima for each creature goaded this way. (Until your next turn, the goaded creatures attack each combat if able and attack a player other than you if able.)",
    )],
    ..oracle::KAIMA_THE_FRACTURED_CALM
};
