use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::return_first_target_to_battlefield_tapped,
            "When Annie Flash enters, if you cast it, return target permanent card with mana value 3 or less from your graveyard to the battlefield tapped.",
        )
        .condition(triggers::if_you_cast_it)
        .targets(&[targets::PERMANENT_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD]),
        triggered(
            triggers::THIS_BECOMES_TAPPED,
            library::exile_top_two_play_this_turn,
            "Whenever Annie Flash becomes tapped, exile the top two cards of your library. You may play those cards this turn.",
        ),
    ],
    ..oracle::ANNIE_FLASH_THE_VETERAN
};
