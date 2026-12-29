use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with a +1/+1 counter on it becomes the target of a spell or ability an opponent controls"
/// (CR 115.1, 603.2c): `your_creature_targeted_by_an_opponent`, for a creature that has such a counter as it becomes the target,
/// once for each such creature.
fn your_countered_creature_targeted_by_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::your_creature_targeted_by_an_opponent(q, me, event)?;
    matches!(fired.subject, Target::Object(id) if q.obj(id).counters(CounterKind::PlusOne) > 0).then_some(fired)
}

/// "Whenever you scry, put a +1/+1 counter on each of up to X target creatures, where X is the number of cards looked at while
/// scrying this way." (CR 701.22, 601.2c) and "... you may draw a card." (CR 603.5).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SCRIED, triggers::you_scry_looking_at),
            effects::plus_one_counter_on_each_target,
            "Whenever you scry, put a +1/+1 counter on each of up to X target creatures, where X is the number of cards looked at while scrying this way.",
        )
        .targets(&[targets::CREATURE.between(0, TargetSpec::COUNTED)])
        .counted_by_amount(),
        triggered(
            when_asked(EventMask::BECAME_TARGET, your_countered_creature_targeted_by_an_opponent),
            effects::may_draw_a_card,
            "Whenever a creature you control with a +1/+1 counter on it becomes the target of a spell or ability an opponent controls, you may draw a card.",
        ),
    ],
    ..oracle::ELROND_MASTER_OF_HEALING
};
