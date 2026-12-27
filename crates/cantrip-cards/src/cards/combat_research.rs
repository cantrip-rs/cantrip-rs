use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// The two abilities the enchanted creature is given are its own (CR 113.6, 613.1f): "you" in them is its controller (the
/// ruling, 2022-09-09). "As long as enchanted creature is legendary, it gets +1/+1 and has ward {1}" is one sentence in two
/// layers (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, |g, item| effects::draw(g, item, 1), "Whenever this creature deals combat damage to a player, draw a card."),
        triggers::ward::<1>("Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)"),
    ],
    statics: &[
        static_ability(
            Layer::Ability,
            attach::attached_object,
            statics::grant_delayed_ability,
            "Enchanted creature has \"Whenever this creature deals combat damage to a player, draw a card.\"",
        ),
        static_ability(
            Layer::Ability,
            attach::attached_creature_is_legendary,
            statics::has_delayed_ability::<1>,
            "As long as enchanted creature is legendary, it gets +1/+1 and has ward {1}.",
        ),
        static_ability(
            Layer::PtModify,
            attach::attached_creature_is_legendary,
            statics::plus_pt::<1, 1>,
            "As long as enchanted creature is legendary, it gets +1/+1 and has ward {1}.",
        )
        .continues(),
    ],
    ..oracle::COMBAT_RESEARCH
};
