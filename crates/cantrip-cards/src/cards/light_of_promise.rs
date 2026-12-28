use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    // "Whenever you gain life, put that many +1/+1 counters on this creature." (CR 119.3, 122.1): the life gained in that one
    // event, "you" the creature's controller (CR 113.6).
    delayed: &[triggered(
        triggers::YOU_GAIN_LIFE,
        effects::that_many_counters_on_self::<{ CounterKind::PlusOne as usize }>,
        "Whenever you gain life, put that many +1/+1 counters on this creature.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"Whenever you gain life, put that many +1/+1 counters on this creature.\"",
    )],
    ..oracle::LIGHT_OF_PROMISE
};
