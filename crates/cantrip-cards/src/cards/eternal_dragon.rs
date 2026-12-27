use cantrip_api::*;
use cantrip_mechanics::{effects, typecycling};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{3}{W}{W}: Return this card from your graveyard to your hand. Activate only during your upkeep." (CR 602.2)
        ability(cost("{3}{W}{W}"), effects::return_this_to_hand, "{3}{W}{W}: Return this card from your graveyard to your hand. Activate only during your upkeep.")
            .from(ZoneKind::Graveyard)
            .condition(cantrip_mechanics::your_upkeep),
        typecycling::ability(Subtype::Plains, mana("{2}"), "Plainscycling {2}"),
    ],
    ..oracle::ETERNAL_DRAGON
};
