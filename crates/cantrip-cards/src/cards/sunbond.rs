use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature has \"Whenever you gain life, put that many +1/+1 counters on this creature.\"" (CR 113.8, 119.3, 122.1):
/// the granted trigger is controlled by the enchanted creature's controller, so "you" is that player, not the Aura's; the life
/// gained in that one event is the number of counters, and the creature is the one the ability is on. Ageless Entity has the same text.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(
        triggers::YOU_GAIN_LIFE,
        effects::that_many_counters_on_self::<{ CounterKind::PlusOne as usize }>,
        "Whenever you gain life, put that many +1/+1 counters on this creature.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"Whenever you gain life, put that many +1/+1 counters on this creature.\"",
    )],
    ..oracle::SUNBOND
};
