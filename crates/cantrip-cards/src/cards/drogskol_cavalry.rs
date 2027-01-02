use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Spirit you control enters, you gain 2 life." (CR 603.2): the entering permanent's type is read through the
/// words of this card (CR 612.2), and this creature's own entry is not another Spirit's.
/// "{3}{W}: Create a 1/1 white Spirit creature token with flying." (CR 111.1): that token is another Spirit, so it gains the life.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Spirit) }>),
            effects::gain_life_amount::<2>,
            "Whenever another Spirit you control enters, you gain 2 life.",
        ),
        ability(cost("{3}{W}"), tokens::create_a_white_flying_spirit, "{3}{W}: Create a 1/1 white Spirit creature token with flying."),
    ],
    ..oracle::DROGSKOL_CAVALRY
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
