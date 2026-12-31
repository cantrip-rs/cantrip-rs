use cantrip_api::*;
use cantrip_mechanics::triggers::{this_or_another_of_subtype_you_control_enters, YOUR_UPKEEP};
use cantrip_mechanics::{effects, lands, targets, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Human) }>),
            effects::tap_targets,
            "Whenever this creature or another Human you control enters, tap target creature an opponent controls.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        triggered(YOUR_UPKEEP, tokens::create_human_soldiers::<1>, "At the beginning of your upkeep, create a 1/1 white Human Soldier creature token."),
    ],
    ..oracle::LOSSARNACH_CAPTAIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
