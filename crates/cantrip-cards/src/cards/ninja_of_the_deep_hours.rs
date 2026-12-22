use cantrip_api::*;
use cantrip_mechanics::{effects, ninjutsu::ninjutsu, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{1}{U}"),
            "Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        // "Whenever this creature deals combat damage to a player, you may draw a card." (CR 510.2, 603.2, 121.3)
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, effects::may_draw_a_card, "Whenever this creature deals combat damage to a player, you may draw a card."),
    ],
    ..oracle::NINJA_OF_THE_DEEP_HOURS
};
