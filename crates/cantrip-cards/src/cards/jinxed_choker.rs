use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent gains control of this artifact and puts a charge counter on it" (CR 611.2a, 122.1): that opponent is the one who
/// puts the counter on it.
fn target_opponent_gains_control_and_a_charge_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.gain_control(item.object, item.object, player, Duration::Indefinite);
        g.add_counters_by(player, item.object, CounterKind::Charge, 1);
    }
    Ok(())
}

/// "Deals damage to you equal to the number of charge counters on it" (CR 608.2h): the number as the trigger resolves, or as the
/// artifact last was on the battlefield.
fn deals_damage_equal_to_its_charge_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.obj(item.object).counters(CounterKind::Charge) as u32;
    g.damage(item.object, Target::Player(item.controller), n);
    Ok(())
}

/// "Put a charge counter on this artifact or remove one from it" (CR 608.2d): chosen as the ability resolves. An impossible
/// option can't be chosen, so nothing is asked when the artifact has no counter to remove, or has one and can't have another put on
/// it (Solemnity): the other is done.
fn put_a_charge_counter_or_remove_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new(
        "PutCounter", "put a charge counter on this artifact?", "If you don't, remove one.", "Put a counter", "Remove a counter",
    );
    if !is_live(g, item.object) {
        return Ok(());
    }
    let can_remove = g.obj(item.object).counters(CounterKind::Charge) > 0;
    let can_put = !g.counters_banned(item.object, g.controller(item.object), CounterKind::Charge);
    let put = !can_remove || (can_put && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&QUESTION))?);
    if put {
        g.add_counters(item.object, CounterKind::Charge, 1);
    } else {
        g.remove_counters(item.object, CounterKind::Charge, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            target_opponent_gains_control_and_a_charge_counter,
            "At the beginning of your end step, target opponent gains control of this artifact and puts a charge counter on it.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(
            triggers::YOUR_UPKEEP,
            deals_damage_equal_to_its_charge_counters,
            "At the beginning of your upkeep, this artifact deals damage to you equal to the number of charge counters on it.",
        ),
        ability(cost("{3}"), put_a_charge_counter_or_remove_one, "{3}: Put a charge counter on this artifact or remove one from it."),
    ],
    ..oracle::JINXED_CHOKER
};
