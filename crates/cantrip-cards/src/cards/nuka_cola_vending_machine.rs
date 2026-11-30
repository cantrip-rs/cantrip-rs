use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}, {T}"), tokens::create_a_food_token, "{1}, {T}: Create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        // "Whenever you sacrifice a Food" (CR 701.21a, 603.2c): each Food you sacrifice, token or not, as a cost or by an
        // effect, triggers it once, so two sacrificed at once make two Treasures (CR 111.10a), each entering tapped.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Food) }>),
            |g, item| tokens::create_tapped_treasure(g, item.controller),
            "Whenever you sacrifice a Food, create a tapped Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
        )
        .on_sacrifice(),
    ],
    ..oracle::NUKA_COLA_VENDING_MACHINE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD, &tokens::TREASURE];
