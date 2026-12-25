use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::{THIS_ENTERS, THIS_LEAVES}};
use cantrip_oracle as oracle;

/// The leaves trigger looks back (CR 603.6c, 603.10a), so it fires however Thragtusk leaves (dies, is bounced or exiled), and the
/// Beast is made for its controller as it last was.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::gain_life_amount::<5>, "When this creature enters, you gain 5 life."),
        triggered(THIS_LEAVES, tokens::create_a_3_3_beast, "When this creature leaves the battlefield, create a 3/3 green Beast creature token."),
    ],
    ..oracle::THRAGTUSK
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3];
