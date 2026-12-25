use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::may_have_first_target_player_discard_a_card,
            "When this creature enters, if you control two or more Swamps, you may have target player discard a card.",
        )
        .targets(&[targets::PLAYER])
        .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Swamp) }>),
        triggered(
            triggers::THIS_ENTERS,
            effects::may_put_first_target_on_top_of_library,
            "When this creature enters, if you control two or more Forests, you may put target card from your graveyard on top of your library.",
        )
        .targets(&[targets::CARD_IN_YOUR_GRAVEYARD])
        .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Forest) }>),
    ],
    ..oracle::HAG_HEDGE_MAGE
};
