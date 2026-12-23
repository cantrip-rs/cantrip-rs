use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            attach::attached_object,
            statics::grant_delayed_ability,
            "Enchanted land has \"{T}, Pay 1 life: Draw a card.\"",
        ),
    ],
    delayed: &[
        ability(
            TAP.and(life(1)),
            |g, item| effects::draw(g, item, 1),
            "{T}, Pay 1 life: Draw a card.",
        ),
    ],
    enchant: Some(targets::LAND),
    ..oracle::UNDERWORLD_CONNECTIONS
};
