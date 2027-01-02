use cantrip_api::*;
use cantrip_mechanics::{damage_target, kicker as kicked, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. If this spell was kicked, it deals damage equal to that permanent's mana value to target
/// creature." (CR 702.33g, 601.2c, 608.2b): the creature is a target only if the spell was kicked. An artifact or enchantment that is no
/// longer a legal target tells no mana value, so no damage is dealt (the ruling); one that isn't destroyed still does. The mana value is
/// the permanent's as it was on the battlefield (CR 608.2h).
fn thunder(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let damage = g.mana_value(permanent);
    g.destroy(permanent);
    if kicked::with_first(item) {
        g.end_sentence();
        damage_target(g, item, 1, damage);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{R}")),
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT, targets::CREATURE.between(0, 0).if_paid(1, 1)], thunder),
    ..oracle::ORIMS_THUNDER
};
