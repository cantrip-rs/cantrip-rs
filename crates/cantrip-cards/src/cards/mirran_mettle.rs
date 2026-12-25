use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, targets};
use cantrip_oracle as oracle;

/// Metalcraft (CR 207.2c): the target gets +4/+4 instead of +2/+2 while its controller controls three or more artifacts, counted as it
/// resolves (CR 608.2h).
fn pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if artifacts_you_control(g, item.controller) >= 3 {
        effects::target_creature_gets::<4, 4>(g, item)
    } else {
        effects::target_creature_gets::<2, 2>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump),
    ..oracle::MIRRAN_METTLE
};
