use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "{3}{G}: Create a 1/1 green Saproling creature token." (CR 111.1, 602.2)
/// "{3}{W}: Creatures you control get +1/+1 until end of turn." (CR 611.2)
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}{G}"),
            |g, item| {
                tokens::create(g, item.controller, &tokens::SAPROLING, 1)?;
                Ok(())
            },
            "{3}{G}: Create a 1/1 green Saproling creature token.",
        ),
        ability(
            cost("{3}{W}"),
            effects::creatures_you_control_get::<1, 1>,
            "{3}{W}: Creatures you control get +1/+1 until end of turn.",
        ),
    ],
    ..oracle::SELESNYA_GUILDMAGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
