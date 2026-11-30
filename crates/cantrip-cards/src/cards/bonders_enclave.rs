use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        // "Activate only if ..." is an activation instruction, not part of the effect (CR 602.1b): checked as the ability is
        // activated (CR 602.5) and never again (the card's rulings).
        ability(cost("{3}").and(TAP), |g, item| effects::draw(g, item, 1), "{3}, {T}: Draw a card. Activate only if you control a creature with power 4 or greater.")
            .condition(ferocious::you_control_asked),
    ],
    ..oracle::BONDERS_ENCLAVE
};
