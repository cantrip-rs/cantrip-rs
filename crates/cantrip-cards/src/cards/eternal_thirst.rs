use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature has lifelink and 'Whenever a creature an opponent controls dies, put a +1/+1 counter on this
/// creature.'" (CR 613.1f, 603.2, 113.7): the ability is the creature's, so "opponent" is judged from its controller.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(
        triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
        effects::plus_one_counter_on_this,
        "Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature.",
    )],
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_lifelink, "Enchanted creature has lifelink."),
        static_ability(
            Layer::Ability,
            attach::attached_object,
            statics::grant_delayed_ability,
            "Enchanted creature has \"Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature.\"",
        ),
    ],
    ..oracle::ETERNAL_THIRST
};
