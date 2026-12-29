use cantrip_api::*;
use cantrip_mechanics::{lands, morph, offering};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { ways: &[morph::way(return_to_hand(1, offering::of_subtype::<{ lands::sub(Subtype::Bird) }>), "Morph\u{2014}Return a Bird you control to its owner's hand.")], ..oracle::RAVEN_GUILD_INITIATE };
