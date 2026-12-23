use cantrip_api::*;
use cantrip_mechanics::{goad, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "As long as your life total is less than or equal to half your starting life total, ~ has indestructible" (CR 613.1f, 604.2):
/// only the source itself, while its controller's life total is at most half the one they started with (CR 103.4). Asked again
/// whenever characteristics are computed, so it turns on and off with the life total. Cecil, Dark Knight tests the same half.
fn itself_at_most_half_starting_life(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let state = q.state();
    let player = state.player(q.controller(source));
    source == affected && player.life as i64 * 2 <= player.starting_life as i64
}

/// "Put a +1/+1 counter on target creature and goad it" (CR 122.1, 701.15a): the counter and the goad both go to the one target,
/// and nothing happens if that creature is no longer a legal target (CR 608.2b).
fn counter_and_goad_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    goad::goad(g, item, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_creature_you_control_dies),
        counter_and_goad_target_creature,
        "Whenever another nontoken creature you control dies, put a +1/+1 counter on target creature and goad it. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)",
    )
    .targets(&[targets::CREATURE])],
    statics: &[static_ability(
        Layer::Ability,
        itself_at_most_half_starting_life,
        statics::have_indestructible,
        "As long as your life total is less than or equal to half your starting life total, Bhaal has indestructible.",
    )],
    ..oracle::BHAAL_LORD_OF_MURDER
};
