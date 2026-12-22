use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_mechanics::{effects, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::that_player_discards_a_card,
            "Whenever this creature deals combat damage to a player, that player discards a card.",
        ),
        unearth::ability(mana("{1}{B}"), "Unearth {1}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::SEDRAXIS_SPECTER
};
