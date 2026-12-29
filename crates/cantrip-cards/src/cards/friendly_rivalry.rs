use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Up to one other target legendary creature you control" (CR 115.1, 115.3, 205.4a): a legendary creature its caster
/// controls that isn't the creature already chosen first.
fn other_legendary_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::LEGENDARY_CREATURE_YOU_CONTROL.filter)(q, asker, t) && !q.chosen_targets().contains(&t)
}

/// "Target creature you control and up to one other target legendary creature you control each deal damage equal to their power
/// to target creature you don't control." (CR 120.2, 608.2b): `fight::targets_each_bite_last`.
fn deal_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::targets_each_bite_last(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            targets::CREATURE_YOU_CONTROL,
            target(other_legendary_creature_you_control).optional(),
            targets::CREATURE_YOU_DONT_CONTROL,
        ],
        deal_damage,
    ),
    ..oracle::FRIENDLY_RIVALRY
};
