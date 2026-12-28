use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with defender" (CR 115.1, 702.3).
fn creature_with_defender(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).has(Keyword::Defender))
}

/// "Smash to Dust deals 1 damage to each creature your opponents control." (CR 120.3): all at once.
fn smash_opponents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_opponents_control(g, item, 1);
    Ok(())
}

/// Choose one (CR 700.2).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target creature with defender.").targets(&[target(creature_with_defender)]),
    mode(smash_opponents, "Smash to Dust deals 1 damage to each creature your opponents control."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SMASH_TO_DUST };
