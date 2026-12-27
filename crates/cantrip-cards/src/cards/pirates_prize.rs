use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Draw two cards. Create a Treasure token." (CR 121.1, 111.10a)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_cards_and_create_treasures::<2, 1>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::PIRATES_PRIZE };

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
