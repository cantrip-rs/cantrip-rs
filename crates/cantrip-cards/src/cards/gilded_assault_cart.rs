use cantrip_api::*;
use cantrip_mechanics::{crew::crew, effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
        ability(sacrifice(2, filters::treasure), effects::return_this_to_hand, "Sacrifice two Treasures: Return this card from your graveyard to your hand.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::GILDED_ASSAULT_CART
};
