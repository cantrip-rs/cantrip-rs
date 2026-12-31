use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], tokens::create_a_saproling), ..oracle::SPROUT };

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
