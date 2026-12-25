use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Explosive Welcome deals 5 damage to any target and 3 damage to any other target. Add {R}{R}{R}." (CR 120.3, 608.2c): both
/// damages are dealt together, each to its own target if that is still legal, and the mana is added while either one is.
fn five_and_three_damage_then_add_three_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_two_targets::<5, 3>(g, item)?;
    g.end_sentence();
    g.add_mana(item.controller, Mana::R, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY, targets::ANY_TARGET_OTHER_THAN_THOSE_CHOSEN], five_and_three_damage_then_add_three_red),
    ..oracle::EXPLOSIVE_WELCOME
};
