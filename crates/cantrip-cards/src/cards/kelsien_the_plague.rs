use cantrip_api::*;
use cantrip_mechanics::{damage_target, delayed, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Kelsien gets +1/+1 for each experience counter you have" (CR 613.4c, 122.1), as the `apply` of a `Layer::PtModify` static: the
/// controller's experience counters are counted each time the layer is, so one you get at once counts.
fn plus_one_plus_one_per_experience_counter_you_have(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = q.state().player(q.controller(source)).experience() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "Kelsien deals 1 damage to target creature you don't control. When that creature dies this turn, you get an experience counter"
/// (CR 603.7a-c): the delayed trigger is set up before the damage, so a creature that 1 damage kills is watched as it dies.
fn ping_and_watch_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    delayed::this_turn_watching(g, item, creature);
    damage_target(g, item, 0, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, ping_and_watch_that_creature, "{T}: Kelsien deals 1 damage to target creature you don't control. When that creature dies this turn, you get an experience counter.")
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL])],
    delayed: &[triggered(triggers::THIS_DIES, effects::get_an_experience_counter, "When that creature dies this turn, you get an experience counter.")],
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_one_plus_one_per_experience_counter_you_have,
        "Kelsien gets +1/+1 for each experience counter you have.",
    )],
    ..oracle::KELSIEN_THE_PLAGUE
};
