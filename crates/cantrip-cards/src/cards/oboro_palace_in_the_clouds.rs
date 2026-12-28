use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(cost("{1}"), effects::return_this_to_hand, "{1}: Return Oboro to its owner's hand."),
    ],
    ..oracle::OBORO_PALACE_IN_THE_CLOUDS
};
