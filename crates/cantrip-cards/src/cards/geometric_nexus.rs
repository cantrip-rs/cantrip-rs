use cantrip_api::pay::PayRule;
use cantrip_api::*;
use cantrip_mechanics::{counters, tokens, triggers::INSTANT_OR_SORCERY_SPELL_A_PLAYER_CASTS};
use cantrip_oracle as oracle;

/// "Remove all charge counters from this artifact" as a cost (CR 118.3, 122.1): every one there is, with no number to announce.
static REMOVE_ALL_CHARGE_COUNTERS: PayRule = counters::remove_all_from_this::<{ CounterKind::Charge as usize }>(|_, _| "Remove all charge counters".into());

/// "Whenever a player casts an instant or sorcery spell, put a number of charge counters on this artifact equal to that spell's mana
/// value" (CR 122.1, 608.2c): the spell's mana value as the trigger resolves.
fn charge_counters_for_the_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let amount = g.mana_value(spell) as i32;
    if amount > 0 {
        g.add_counters(item.object, CounterKind::Charge, amount);
    }
    Ok(())
}

/// "Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of charge counters removed
/// this way" (CR 111.1, 122.1): `item.counted` is the number there were as the ability was activated, all of which the cost removed.
fn make_fractal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_with_counters(g, item.controller, &tokens::FRACTAL, item.counted as i32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            INSTANT_OR_SORCERY_SPELL_A_PLAYER_CASTS,
            charge_counters_for_the_spell,
            "Whenever a player casts an instant or sorcery spell, put a number of charge counters on this artifact equal to that spell's mana value.",
        ),
        ability(
            cost("{6}, {T}").and(part(&REMOVE_ALL_CHARGE_COUNTERS, 1)),
            make_fractal,
            "{6}, {T}, Remove all charge counters from this artifact: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of charge counters removed this way.",
        )
        .counted_by(counters::on_this::<{ CounterKind::Charge as usize }>),
    ],
    ..oracle::GEOMETRIC_NEXUS
};
