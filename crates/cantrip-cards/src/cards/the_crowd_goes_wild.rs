use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Support X." (CR 701.41a: a +1/+1 counter on each of up to X target creatures), then "Each creature with a +1/+1 counter on it
/// gains trample until end of turn.": every creature that has one as the second sentence is followed, whoever controls it, the
/// creatures just supported among them, and none that gets one later (CR 611.2c).
fn support_then_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_each_target(g, item)?;
    g.end_sentence();
    let creatures: Vec<ObjectId> = effects::creatures_on_the_battlefield(&*g)
        .into_iter()
        .filter(|&id| g.obj(id).counters(CounterKind::PlusOne) > 0)
        .collect();
    instruction(g, |g| {
        for id in creatures {
            cantrip_mechanics::trample_until_end_of_turn(g, item.object, id);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::COUNTED)], support_then_trample),
    ..oracle::THE_CROWD_GOES_WILD
};
