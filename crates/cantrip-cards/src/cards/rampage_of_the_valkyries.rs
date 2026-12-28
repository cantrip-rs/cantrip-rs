use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_an_angel, "When this enchantment enters, create a 4/4 white Angel creature token with flying and vigilance."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Angel) }>),
            effects::each_opponent_sacrifices_creatures::<1>,
            "Whenever an Angel you control dies, each other player sacrifices a creature of their choice.",
        ),
    ],
    ..oracle::RAMPAGE_OF_THE_VALKYRIES
};

pub static EXTRA: &[&CardDef] = &[&tokens::ANGEL];
