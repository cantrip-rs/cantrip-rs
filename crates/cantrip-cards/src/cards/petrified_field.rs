use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            TAP.and(SACRIFICE_THIS),
            effects::return_first_target_to_hand,
            "{T}, Sacrifice this land: Return target land card from your graveyard to your hand.",
        )
        .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::PETRIFIED_FIELD
};
