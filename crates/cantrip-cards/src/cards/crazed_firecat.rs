use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

fn a_counter_for_each_flip_won(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = effects::flip_until_you_lose(g, item.controller);
    g.end_sentence();
    g.add_counters(item.object, CounterKind::PlusOne, won as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, a_counter_for_each_flip_won,
        "When this creature enters, flip a coin until you lose a flip. Put a +1/+1 counter on this creature for each flip you won.")],
    ..oracle::CRAZED_FIRECAT
};
