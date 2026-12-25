use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, tokens};
use cantrip_oracle as oracle;

/// "Incubate X twice, where X is the number of lands you control" (CR 701.53a, 608.2h): X is counted once, as the spell resolves,
/// and both Incubators get that many +1/+1 counters, the first made before the second, under this spell's controller's control.
fn incubate_lands_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = lands_you_control(g, you) as i32;
    tokens::incubate(g, you, x)?;
    tokens::incubate(g, you, x)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], incubate_lands_twice),
    ..oracle::GLISTENING_DAWN
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
