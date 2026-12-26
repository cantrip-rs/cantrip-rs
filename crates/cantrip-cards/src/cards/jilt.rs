use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. If this spell was kicked, it deals 2 damage to another target creature." The
/// second target is there only if the spell was kicked (CR 702.33g, 601.2c), so an unkicked spell has nobody to deal the damage
/// to. Each part is carried out if its own target is still legal, whatever became of the other one (CR 608.2b).
fn jilt(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    damage_target(g, item, 1, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{R}")),
    spell: spell(
        &[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN.between(0, 0).if_paid(1, 1)],
        jilt,
    ),
    ..oracle::JILT
};
