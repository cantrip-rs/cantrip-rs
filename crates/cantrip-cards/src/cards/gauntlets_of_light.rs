use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +0/+2 and assigns combat damage equal to its toughness rather than its power. Enchanted creature
/// has '{2}{W}: Untap this creature.'" (CR 613.4c, 510.1a, 613.1f). The combat damage rule is the Aura's own
/// (`damage_by_toughness`), so power itself is unchanged (ruling). The untap ability is the creature's: whoever controls it
/// activates it, and the creature is its source (CR 113.7).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[ability(cost("{2}{W}"), effects::untap_self, "{2}{W}: Untap this creature.")],
    statics: &[
        static_ability(
            Layer::PtModify,
            attach::attached_object,
            statics::plus_pt::<0, 2>,
            "Enchanted creature gets +0/+2 and assigns combat damage equal to its toughness rather than its power.",
        ),
        static_ability(Layer::Ability, attach::attached_object, statics::grant_delayed_ability, "Enchanted creature has \"{2}{W}: Untap this creature.\""),
    ],
    damage_by_toughness: &[attach::attached_to_it],
    ..oracle::GAUNTLETS_OF_LIGHT
};
