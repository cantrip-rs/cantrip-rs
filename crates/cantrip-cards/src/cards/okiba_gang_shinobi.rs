use cantrip_api::*;
use cantrip_mechanics::{effects, ninjutsu::ninjutsu, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{3}{B}"),
            "Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::that_player_discards_cards::<2>,
            "Whenever this creature deals combat damage to a player, that player discards two cards.",
        ),
    ],
    ..oracle::OKIBA_GANG_SHINOBI
};
