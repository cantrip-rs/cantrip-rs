use cantrip_api::*;
use cantrip_mechanics::{effects, raid};
use cantrip_oracle as oracle;

/// "Add {R}{W}{B}" (CR 106.4) is a triggered ability that uses the stack, as it is no mana ability (CR 605.1b; the 2014-09-20 ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[raid::enters(
        effects::add_one_each_of_three_kinds::<{ Mana::R as u8 }, { Mana::W as u8 }, { Mana::B as u8 }>,
        "Raid \u{2014} When this creature enters, if you attacked this turn, add {R}{W}{B}.",
    )
    .produces_mana()],
    ..oracle::MARDU_WARSHRIEKER
};
