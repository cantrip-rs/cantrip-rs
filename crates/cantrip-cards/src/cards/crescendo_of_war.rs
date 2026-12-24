use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers::EACH_UPKEEP};
use cantrip_oracle as oracle;

/// "Blocking creatures you control" (CR 509.1g, 613.1f): a creature of the source's controller that is blocking, as the
/// earlier layers made it. Re-asked on every pass, so a creature that stops blocking loses the bonus.
fn blocking_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = q.state();
    so_far.is(CardType::Creature)
        && state.obj(affected).controller == state.obj(source).controller
        && state.blockers.contains(&affected)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(EACH_UPKEEP, effects::counters_on_self::<{ CounterKind::Strife as usize }, 1>, "At the beginning of each upkeep, put a strife counter on this enchantment.")],
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::attacking_creatures,
            statics::plus_one_power_per_counter_on_this::<{ CounterKind::Strife as usize }>,
            "Attacking creatures get +1/+0 for each strife counter on this enchantment.",
        ),
        static_ability(
            Layer::PtModify,
            blocking_creatures_you_control,
            statics::plus_one_power_per_counter_on_this::<{ CounterKind::Strife as usize }>,
            "Blocking creatures you control get +1/+0 for each strife counter on this enchantment.",
        ),
    ],
    ..oracle::CRESCENDO_OF_WAR
};
