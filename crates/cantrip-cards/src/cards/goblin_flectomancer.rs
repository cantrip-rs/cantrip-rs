use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ChangeTargets",
    "change the targets of the spell?",
    "Chosen as the ability resolves; each target changes to another legal target the controller chooses",
    "Change the targets",
    "Don't",
);

/// "You may change the targets of target instant or sorcery spell" (CR 115.7a, 608.2d): asked as the ability resolves; on a yes its
/// controller chooses another legal target for each of the spell's targets, and with none for one of them no target changes.
fn may_change_the_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.target_legal(item, 0) && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::change_first_target(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, may_change_the_targets, "Sacrifice this creature: You may change the targets of target instant or sorcery spell.")
        .targets(&[targets::INSTANT_OR_SORCERY_SPELL])],
    ..oracle::GOBLIN_FLECTOMANCER
};
