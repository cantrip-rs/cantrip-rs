use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target nonblack creature gets -1/-1 until end of turn. Threshold — If there are seven or more cards in your graveyard, instead
/// destroy that creature. It can't be regenerated." (CR 701.8, 701.19c, 608.2c): the threshold is read as the spell resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cantrip_mechanics::threshold(g, item.controller) {
        cantrip_mechanics::destroy_target_no_regen(g, item, 0);
        Ok(())
    } else {
        effects::target_creature_gets::<-1, -1>(g, item)
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::NONBLACK_CREATURE], effect), ..oracle::TOXIC_STENCH };
