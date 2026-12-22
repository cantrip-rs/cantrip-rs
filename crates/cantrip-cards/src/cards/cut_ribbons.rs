use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Cut deals 4 damage to target creature." (CR 120.3)
pub static CUT: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::damage_first_target::<4>), ..oracle::CUT };

/// "Each opponent loses X life." (CR 119.3): X is the spell's X, every opponent losing it together.
fn ribbons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, item.x as i32);
    Ok(())
}

pub static RIBBONS: CardDef = CardDef { spell: spell(&[], ribbons), ..oracle::RIBBONS };

pub static CARD: CardDef = CardDef { split: Some((&CUT, &RIBBONS)), ..oracle::CUT_RIBBONS };
pub static EXTRA: &[&CardDef] = &[&CUT, &RIBBONS];
