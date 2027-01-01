use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying for each +1/+1 counter on this
/// creature" (CR 608.2h, 122.1, 111.4): the +1/+1 counters it had as it last existed on the battlefield, so a -1/-1 kill still
/// counts them. Zero counters make no Thopters, and it is under the controller it had as it died (CR 603.10a).
fn create_a_thopter_for_each_plus_one_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.obj(item.object).counters(CounterKind::PlusOne);
    tokens::create(g, item.controller, &tokens::THOPTER, n as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[
        triggered(
            triggers::THIS_DIES,
            create_a_thopter_for_each_plus_one_counter,
            "When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying for each +1/+1 counter on this creature.",
        ),
        ability(cost("{1}, {T}"), effects::plus_one_counter_on_this, "{1}, {T}: Put a +1/+1 counter on this creature."),
    ],
    ..oracle::HANGARBACK_WALKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
