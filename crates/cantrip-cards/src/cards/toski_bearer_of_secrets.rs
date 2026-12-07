use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            statics::itself,
            statics::attacks_each_combat_if_able,
            "Toski attacks each combat if able.",
        ),
    ],
    abilities: &[
        triggered(when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player), |g, item| effects::draw(g, item, 1), "Whenever a creature you control deals combat damage to a player, draw a card."),
    ],
    ..oracle::TOSKI_BEARER_OF_SECRETS
};
