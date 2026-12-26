use cantrip_api::*;
use cantrip_mechanics::effects::return_exiled_to_hand;
use cantrip_mechanics::library::exile_top_card_face_down_unseen;
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(CREATURE_YOU_CONTROL_ATTACKS, exile_top_card_face_down_unseen, "Whenever a creature you control attacks, exile the top card of your library face down. (You can't look at it.)"),
        ability(cost("{1}{R}").and(DISCARD_HAND).and(SACRIFICE_THIS), return_exiled_to_hand, "{1}{R}, Discard your hand, Sacrifice this enchantment: Put all cards exiled with this enchantment into their owners' hands."),
    ],
    ..oracle::CONNECTING_THE_DOTS
};
