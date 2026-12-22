use cantrip_api::*;
use cantrip_mechanics::{partner_with, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::WARRIOR_WHITE];

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Blaring Captain", "Partner with Blaring Captain (When this creature enters, target player may put Blaring Captain into their hand from their library, then shuffle.)"),
        ability(
            cost("{2}{W}"),
            |g, item| {
                tokens::create(g, item.controller, &tokens::WARRIOR_WHITE, 1)?;
                Ok(())
            },
            "{2}{W}: Create a 1/1 white Warrior creature token.",
        ),
    ],
    ..oracle::BLARING_RECRUITER
};
