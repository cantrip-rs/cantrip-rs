use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you draw your second card each turn, create a 1/1 white Human Soldier creature token" (CR 121.1, 603.2, 111.4).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DRAW_YOUR_SECOND_CARD,
        tokens::create_human_soldiers::<1>,
        "Whenever you draw your second card each turn, create a 1/1 white Human Soldier creature token.",
    )],
    ..oracle::PRINCE_IMRAHIL_THE_FAIR
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
