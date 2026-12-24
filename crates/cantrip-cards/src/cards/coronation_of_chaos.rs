use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets};
use cantrip_oracle as oracle;

/// "Up to three target creatures can't block this turn. Goad them." (CR 509.1b, 701.15a)
fn cant_block_and_goad_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_target_cant_block_this_turn(g, item)?;
    g.end_sentence();
    goad::goad_targets(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 3)], cant_block_and_goad_them),
    ..oracle::CORONATION_OF_CHAOS
};
