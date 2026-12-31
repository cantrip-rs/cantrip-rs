use cantrip_api::*;
use cantrip_mechanics::dethrone;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        dethrone::TRIGGER,
        // "Pay 3 life: Add {R}." A mana ability (CR 605.1a), payable only with 3 life or more (CR 119.4).
        mana_ability(life(3), add(Mana::R), "Pay 3 life: Add {R}."),
    ],
    ..oracle::TREASONOUS_OGRE
};
