use cantrip_api::*;
use cantrip_mechanics::{disguise, triggers};
use cantrip_oracle as oracle;

/// "You may choose new targets for any number of other spells and/or abilities" (CR 115.7d-f): every other spell and ability on the stack is
/// gone through, and one whose targets are all kept is one not chosen. Each new target must be legal, and how many there are and how
/// damage is divided stay as they were (the rulings).
fn choose_new_targets_for_the_others(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<Target> = g
        .state()
        .stack
        .iter()
        .filter(|other| other.serial != item.serial)
        .map(|other| if other.kind == StackKind::Spell { Target::Object(other.object) } else { Target::Ability(other.serial) })
        .collect();
    for other in others {
        g.choose_new_targets(other, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[disguise::way(Cost::mana(mana("{1}{R}")), "Disguise {1}{R}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        choose_new_targets_for_the_others,
        "When this creature is turned face up, you may choose new targets for any number of other spells and/or abilities.",
    )],
    ..oracle::BOLTBENDER
};
