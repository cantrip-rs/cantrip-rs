use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// The granted ability is the enchanted creature's own (CR 113.8, 613.1f): that creature's controller activates it, and "this
/// creature" is it, not the Aura.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::THIS_ENTERS, effects::draw_a_card, "When this Aura enters, draw a card.")],
    delayed: &[ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn.")],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"{R}: This creature gets +1/+0 until end of turn.\"",
    )],
    ..oracle::DRAGON_MANTLE
};
