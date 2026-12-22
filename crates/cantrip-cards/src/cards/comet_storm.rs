use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "Comet Storm deals X damage to each of them" (CR 120.3, 608.2b).
fn x_damage_to_each_of_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{1}")),
    // "Choose any target, then choose another target for each time this spell was kicked."
    spell: spell(&[targets::ANY.another_for_each_kick()], x_damage_to_each_of_them),
    ..oracle::COMET_STORM
};
