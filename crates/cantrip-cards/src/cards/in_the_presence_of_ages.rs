use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], library::reveal_four_and_take_a_creature_and_or_a_land), ..oracle::IN_THE_PRESENCE_OF_AGES };
