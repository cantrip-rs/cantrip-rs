use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], mana::add_one_of_each_color), ..oracle::CHANNEL_THE_SUNS };
