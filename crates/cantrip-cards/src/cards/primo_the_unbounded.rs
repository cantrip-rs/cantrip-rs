use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "This creature enters with twice X +1/+1 counters on it" (CR 614.1c, 107.3m): X as it was cast, 0 if it wasn't.
fn twice_x_counters(_: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::PlusOne as usize] += 2 * entering.x as i32;
    Ok(())
}

/// "Whenever one or more creatures you control with base power 0 deal combat damage to a player" (CR 510.2, 603.2c, 613.4b): the
/// base power, as it deals the damage, is what layers 7a and 7b leave, whatever counters or pumps make of its power. One trigger
/// for each player damaged, the damage of all of them added (`sums_per_subject`).
fn creatures_with_base_power_0_deal_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_deals_combat_damage_to_player_for_amount(q, me, event)?;
    let Event::Damage { source, .. } = *event else { return None };
    (q.chars(source).base_power == Some(0)).then_some(fired)
}

/// "Create a 0/0 green and blue Fractal creature token. Put a number of +1/+1 counters on it equal to the damage dealt." (CR
/// 111.1, 122.1, 608.2c).
fn fractal_with_that_many_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_with_counters(g, item.controller, &tokens::FRACTAL, item.data[0] as i32)?;
    Ok(())
}

/// Trample is a core keyword.
pub static CARD: CardDef = CardDef {
    enters: Some(twice_x_counters),
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creatures_with_base_power_0_deal_combat_damage),
        fractal_with_that_many_counters,
        "Whenever one or more creatures you control with base power 0 deal combat damage to a player, create a 0/0 green and blue Fractal creature token. Put a number of +1/+1 counters on it equal to the damage dealt.",
    )
    .sums_per_subject()],
    ..oracle::PRIMO_THE_UNBOUNDED
};

pub static EXTRA: &[&CardDef] = &[&tokens::FRACTAL];
