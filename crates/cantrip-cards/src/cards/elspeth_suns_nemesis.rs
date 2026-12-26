use cantrip_api::*;
use cantrip_mechanics::{effects, escape, targets, tokens};
use cantrip_oracle as oracle;

/// "−1: Up to two target creatures you control each get +2/+1 until end of turn." It can be activated with no target (CR 601.2c).
/// Escape (CR 702.138): she can be cast from the graveyard for it, and enters with her usual loyalty.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(-1), effects::targets_get::<2, 1>, "\u{2212}1: Up to two target creatures you control each get +2/+1 until end of turn.")
            .targets(&[targets::CREATURE_YOU_CONTROL.between(0, 2)]),
        ability(loyalty(-2), tokens::create_human_soldiers::<2>, "\u{2212}2: Create two 1/1 white Human Soldier creature tokens."),
        ability(loyalty(-3), effects::gain_life_amount::<5>, "\u{2212}3: You gain 5 life."),
    ],
    ways: &[escape::way(mana("{4}{W}{W}"), 4, "Escape\u{2014}{4}{W}{W}, Exile four other cards from your graveyard.")],
    ..oracle::ELSPETH_SUNS_NEMESIS
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
