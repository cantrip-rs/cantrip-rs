use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Saproling) }>),
            |g, item| effects::damage_each_opponent_and_gain_life(g, item, 1),
            "Whenever a Saproling you control dies, Slimefoot deals 1 damage to each opponent and you gain 1 life.",
        ),
        ability(cost("{4}"), tokens::create_a_saproling, "{4}: Create a 1/1 green Saproling creature token."),
    ],
    ..oracle::SLIMEFOOT_THE_STOWAWAY
};

/// The 1/1 green Saproling creature token the ability makes.
pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
