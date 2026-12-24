use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            effects::that_player_discards_a_card_at_random,
            "Whenever this creature deals combat damage to a player, that player discards a card at random.",
        ),
        ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature."),
    ],
    ..oracle::RAKDOS_RINGLEADER
};
