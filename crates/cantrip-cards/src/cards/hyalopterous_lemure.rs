use cantrip_api::*;
use cantrip_oracle as oracle;
use cantrip_mechanics::effects;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            Cost::mana(ManaCost::ZERO),
            effects::this_gets_and_gains_flying::<-1, 0>,
            "{0}: This creature gets -1/-0 and gains flying until end of turn.",
        ),
    ],
    ..oracle::HYALOPTEROUS_LEMURE
};
