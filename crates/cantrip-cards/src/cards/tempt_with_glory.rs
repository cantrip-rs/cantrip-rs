use cantrip_api::*;
use cantrip_mechanics::{effects, tempting_offer};
use cantrip_oracle as oracle;

/// "Each opponent may put a +1/+1 counter on each creature they control."
const OFFER: Question = Question::new("PutCounters", "put a +1/+1 counter on each creature you control?", "On each creature you control", "Put counters", "Don't");

/// "Put a +1/+1 counter on each creature you control. Each opponent may put a +1/+1 counter on each creature they control. For
/// each opponent who does, put a +1/+1 counter on each creature you control." Once every opponent has decided, the counters of
/// those who accepted are put on together (ruling 2013-10-17); the controller's are then put on again once for each of them,
/// one after another.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_each_creature_you_control(g, item)?;
    let accepted = tempting_offer::accepting_opponents(g, item.controller, |g, opponent| effects::ask_may(g, opponent, item.object, Purpose::Ask(&OFFER)))?;
    let theirs: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| accepted.contains(&g.controller(id))).collect();
    effects::counters_on_each(g, &theirs, CounterKind::PlusOne, 1);
    for _ in &accepted {
        effects::plus_one_counter_on_each_creature_you_control(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TEMPT_WITH_GLORY };
