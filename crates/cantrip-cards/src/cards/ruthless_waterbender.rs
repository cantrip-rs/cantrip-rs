use cantrip_api::*;
use cantrip_mechanics::{effects, your_turn};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        effects::this_gets::<1, 1>,
        "Waterbend {2}: This creature gets +1/+1 until end of turn. Activate only during your turn. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)",
    )
    .waterbend()
    .condition(your_turn)],
    ..oracle::RUTHLESS_WATERBENDER
};
