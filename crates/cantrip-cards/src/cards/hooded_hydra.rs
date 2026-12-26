use cantrip_api::*;
use cantrip_mechanics::{effects, morph, tokens, triggers};
use cantrip_oracle as oracle;

/// "As this creature is turned face up, put five +1/+1 counters on it" (CR 708.11): while it turns up, however it does, so it is never a 0/0
/// anything could see.
fn five_plus_one_counters(g: &mut dyn Game, asker: &Asker) {
    g.add_counters(asker.source, CounterKind::PlusOne, 5);
}

/// "For each +1/+1 counter on it" (CR 603.10a, 608.2h): as it last was on the battlefield.
fn a_snake_for_each_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::PlusOne);
    tokens::create(g, item.controller, &tokens::SNAKE_1_1, counters.max(0) as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{G}{G}")), "Morph {3}{G}{G}")],
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    as_turned_face_up: Some(five_plus_one_counters),
    abilities: &[triggered(triggers::THIS_DIES, a_snake_for_each_counter, "When this creature dies, create a 1/1 green Snake creature token for each +1/+1 counter on it.")],
    ..oracle::HOODED_HYDRA
};

pub static EXTRA: &[&CardDef] = &[&tokens::SNAKE_1_1];
