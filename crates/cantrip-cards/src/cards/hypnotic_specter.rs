use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
            effects::that_player_discards_a_card_at_random,
            "Whenever this creature deals damage to an opponent, that player discards a card at random.",
        ),
    ],
    ..oracle::HYPNOTIC_SPECTER
};
