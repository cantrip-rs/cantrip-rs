use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Human you control enters, tap target creature an opponent controls." (CR 603.2, 115.1): the
/// target is chosen when the trigger goes on the stack; the source's own entering counts too (CR 603.6a).
/// "At the beginning of your upkeep, create a 1/1 white Human Soldier creature token." (CR 503.1a, 111.1)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Human) }>),
            effects::tap_targets,
            "Whenever this creature or another Human you control enters, tap target creature an opponent controls.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        triggered(
            triggers::YOUR_UPKEEP,
            tokens::create_human_soldiers::<1>,
            "At the beginning of your upkeep, create a 1/1 white Human Soldier creature token.",
        ),
    ],
    ..oracle::LOSSARNACH_CAPTAIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
