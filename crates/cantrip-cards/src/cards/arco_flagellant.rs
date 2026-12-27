use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Endurant — Pay 3 life: This creature gains indestructible until end of turn" (CR 611.2a, 702.12): `effects::this_gains_indestructible`
/// on this creature as the ability resolves. Its cost is the three life paid as it is activated (CR 118.3).
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    kicker: multikicker(mana("{2}")),
    abilities: &[
        triggers::SQUAD,
        ability(life(3), effects::this_gains_indestructible, "Endurant — Pay 3 life: This creature gains indestructible until end of turn."),
    ],
    ..oracle::ARCO_FLAGELLANT
};
