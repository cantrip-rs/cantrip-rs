use cantrip_api::*;
use cantrip_mechanics::tokens::{self, ELEMENTAL_4_4_BLUE_RED, INKLING_2_1, SPIRIT_3_2_RED_WHITE};
use cantrip_oracle as oracle;

fn three_mascots(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_one_of_each(g, item, &[&INKLING_2_1, &SPIRIT_3_2_RED_WHITE, &ELEMENTAL_4_4_BLUE_RED])
}

pub static CARD: CardDef = CardDef { spell: spell(&[], three_mascots), ..oracle::MASCOT_EXHIBITION };

pub static EXTRA: &[&CardDef] = &[&INKLING_2_1, &SPIRIT_3_2_RED_WHITE, &ELEMENTAL_4_4_BLUE_RED];
