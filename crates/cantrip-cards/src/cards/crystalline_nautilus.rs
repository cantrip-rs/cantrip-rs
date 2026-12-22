use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, effects, statics, triggers};
use cantrip_oracle as oracle;

/// "When this creature becomes the target of a spell or ability, sacrifice it." (CR 603.2, 701.21a): the ability the
/// enchanted creature has (CR 613.1f). It is not the card's own ability, printed "this permanent": whichever of the two is targeted
/// is the one sacrificed.
const SACRIFICE_WHEN_TARGETED: AbilityDef = triggered(
    triggers::THIS_BECOMES_THE_TARGET_OF_A_SPELL_OR_ABILITY,
    effects::sacrifice_self,
    "When this creature becomes the target of a spell or ability, sacrifice it.",
);

/// Bestow {3}{U}{U} (CR 702.103). Being bestowed changes the card types and subtypes and takes no ability away, so the card's own
/// trigger works for the Aura too.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::CRYSTALLINE_NAUTILUS);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_THE_TARGET_OF_A_SPELL_OR_ABILITY,
        effects::sacrifice_self,
        "When this permanent becomes the target of a spell or ability, sacrifice it.",
    )],
    delayed: &[SACRIFICE_WHEN_TARGETED],
    statics: &[
        // "Enchanted creature gets +4/+4" (CR 613.4c).
        static_ability(
            Layer::PtModify,
            attach::attached_object,
            statics::plus_pt::<4, 4>,
            "Enchanted creature gets +4/+4.",
        ),
        // "... and has ..." the granted sacrifice trigger (CR 613.1f).
        static_ability(
            Layer::Ability,
            attach::attached_object,
            statics::grant_delayed_ability,
            "Enchanted creature has \"When this creature becomes the target of a spell or ability, sacrifice it.\"",
        ),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{3}{U}{U}"),
    ..oracle::CRYSTALLINE_NAUTILUS
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
