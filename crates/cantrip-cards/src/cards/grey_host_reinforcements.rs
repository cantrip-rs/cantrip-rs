use cantrip_api::*;
use cantrip_mechanics::{
    effects, targets,
    triggers::{THIS_ENTERS, ward},
};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::exile_first_target_players_graveyard_then_grow_per_creature_card,
            "When this creature enters, exile target player's graveyard. Put a number of +1/+1 counters on this creature equal to the number of creature cards exiled this way.",
        )
        .targets(&[targets::PLAYER]),
        ward::<3>("Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)"),
    ],
    ..oracle::GREY_HOST_REINFORCEMENTS
};
