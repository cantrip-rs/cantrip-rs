use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

/// "Create a tapped and attacking token that's a copy of it. Put a +1/+1 counter on that token for each +1/+1 counter on this
/// creature. Sacrifice that token at the beginning of the next end step." (CR 707.2, 508.4, 122.1, 603.7): the token is there before it
/// gets the counters, and attacks what its controller chooses.
fn copy_with_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let values = g.copiable_values(item.object);
    let tokens = g.create_token_copies_attacking(values, item.controller, 1, true, None)?;
    let counters = g.obj(item.object).counters(CounterKind::PlusOne);
    g.add_counters_together(&tokens.iter().map(|&token| (token, CounterKind::PlusOne, counters)).collect::<Vec<_>>());
    if !tokens.is_empty() {
        delayed::at_next_end_step_about(g, item, 0, &tokens);
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        copy_with_its_counters,
        "Whenever this creature attacks, create a tapped and attacking token that's a copy of it. Put a +1/+1 counter on that token for each +1/+1 counter on this creature. Sacrifice that token at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::sacrifice_created, "Sacrifice that token at the beginning of the next end step.")],
    ..oracle::FURNACE_BLESSED_CONQUEROR
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}{R/P}"), effects::transform_self, "{5}{R/P}: Transform this creature. Activate only as a sorcery.").sorcery_speed()],
    back: Some(&BACK),
    ..oracle::SUN_BLESSED_GUARDIAN
};
