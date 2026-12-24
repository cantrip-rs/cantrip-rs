use cantrip_api::*;
use cantrip_mechanics::commander;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            TAP.and(SACRIFICE_THIS),
            commander::return_your_commander_to_hand,
            "{T}, Sacrifice this land: Put your commander into your hand from the command zone.",
        ),
    ],
    ..oracle::COMMAND_BEACON
};
