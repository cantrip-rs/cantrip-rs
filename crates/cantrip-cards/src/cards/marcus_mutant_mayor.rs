use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control deals combat damage to a player, draw a card if that creature has a +1/+1 counter on it. If it
/// doesn't, put a +1/+1 counter on it" (CR 510.2, 122.1, 121.1): the test is made as the ability resolves (CR 608.2c), on
/// the creature that dealt the damage (the trigger's subject), as it last was if it has left the battlefield (CR 608.2h). A creature
/// that has left can get no counter.
fn draw_if_it_has_a_counter_else_put_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if g.obj(creature).counters(CounterKind::PlusOne) > 0 {
        effects::draw(g, item, 1)?;
    } else if targets::permanent(g, creature) {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player_about_it),
        draw_if_it_has_a_counter_else_put_one,
        "Whenever a creature you control deals combat damage to a player, draw a card if that creature has a +1/+1 counter on it. If it doesn't, put a +1/+1 counter on it.",
    )],
    ..oracle::MARCUS_MUTANT_MAYOR
};
