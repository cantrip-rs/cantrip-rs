use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::triggers::{of_subtype_you_control_enters, THIS_ENTERS};
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| effects::gain_life(g, item, 1), "When this land enters, you gain 1 life."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, of_subtype_you_control_enters::<{ lands::sub(Subtype::Angel) }>),
            |g, item| effects::gain_life(g, item, 1),
            "Whenever an Angel you control enters, you gain 1 life.",
        ),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
    ],
    ..oracle::SERAPH_SANCTUARY
};
