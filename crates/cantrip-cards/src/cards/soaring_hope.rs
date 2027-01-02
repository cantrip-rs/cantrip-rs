use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::have_flying, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchant creature." "When this Aura enters, you gain 3 life." "Enchanted creature has flying." "{W}: Put this Aura on top of
/// its owner's library." The last is the Aura itself going back to its owner's library (CR 400.3, CR 400.7), not the creature.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::gain_life_amount::<3>,
            "When this Aura enters, you gain 3 life.",
        ),
        ability(
            cost("{W}"),
            effects::put_this_on_top_of_library,
            "{W}: Put this Aura on top of its owner's library.",
        ),
    ],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        have_flying,
        "Enchanted creature has flying.",
    )],
    ..oracle::SOARING_HOPE
};
