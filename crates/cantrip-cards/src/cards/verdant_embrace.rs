use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::{has_delayed_ability, plus_pt};
use cantrip_mechanics::{targets, tokens, triggers::EACH_UPKEEP};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +3/+3 and has 'At the beginning of each upkeep, create a 1/1 green Saproling creature token.'"
/// (CR 613.1f, 613.4c): one ability, whose effect starts in layer 6 and goes on in layer 7c to the same creature (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(
        EACH_UPKEEP,
        tokens::create_a_saproling,
        "At the beginning of each upkeep, create a 1/1 green Saproling creature token.",
    )],
    statics: &[
        static_ability(
            Layer::Ability,
            attached_object,
            has_delayed_ability::<0>,
            "Enchanted creature gets +3/+3 and has \"At the beginning of each upkeep, create a 1/1 green Saproling creature token.\"",
        ),
        static_ability(
            Layer::PtModify,
            attached_object,
            plus_pt::<3, 3>,
            "Enchanted creature gets +3/+3 and has \"At the beginning of each upkeep, create a 1/1 green Saproling creature token.\"",
        )
        .continues(),
    ],
    ..oracle::VERDANT_EMBRACE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
