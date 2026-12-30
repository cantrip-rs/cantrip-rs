use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "This creature enters with a number of +1/+1 counters on it equal to one plus the number of other creatures you control" (CR 614.1c,
/// 614.12): counted as it would enter, so the creature itself is not among the others.
fn one_plus_other_creatures_you_control(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let others = g
        .permanents_of(entering.controller)
        .into_iter()
        .filter(|&id| id != entering.object && g.chars(id).is(CardType::Creature))
        .count() as i32;
    entering.counters[CounterKind::PlusOne as usize] += 1 + others;
    Ok(())
}

/// "create a 1/1 green and white Citizen creature token for each +1/+1 counter on it" (CR 603.10a, 608.2h): the counters it had as it
/// last was on the battlefield.
fn a_citizen_for_each_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::PlusOne);
    tokens::create(g, item.controller, &tokens::CITIZEN, counters.max(0) as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(one_plus_other_creatures_you_control),
    abilities: &[
        triggered(
            triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
            effects::plus_one_counter_on_this,
            "Alliance \u{2014} Whenever another creature you control enters, put a +1/+1 counter on this creature.",
        ),
        triggered(
            triggers::THIS_DIES,
            a_citizen_for_each_counter,
            "When this creature dies, create a 1/1 green and white Citizen creature token for each +1/+1 counter on it.",
        ),
    ],
    ..oracle::BOSSS_CHAUFFEUR
};

pub static EXTRA: &[&CardDef] = &[&tokens::CITIZEN];
