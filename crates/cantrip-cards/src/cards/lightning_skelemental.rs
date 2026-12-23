use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            effects::that_player_discards_cards::<2>,
            "Whenever this creature deals combat damage to a player, that player discards two cards.",
        ),
        triggered(triggers::EACH_END_STEP, effects::sacrifice_self, "At the beginning of the end step, sacrifice this creature."),
    ],
    ..oracle::LIGHTNING_SKELEMENTAL
};
