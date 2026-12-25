use cantrip_api::*;
use cantrip_mechanics::effects::{ask_may, becomes_creature_in_addition, CreatureForm};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "Animate",
    "have this enchantment become a 5/4 Dinosaur creature with trample and haste until end of turn?",
    "Chosen as the ability resolves",
    "Become a creature",
    "Don't",
);

/// "You may have this enchantment become a 5/4 Dinosaur creature with trample and haste in addition to its other types until end of
/// turn" (CR 205.1b, 608.2d).
fn may_become_a_5_4_dinosaur_with_trample_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        becomes_creature_in_addition(g, item, &CreatureForm::new(5, 4, &[Subtype::Dinosaur]).with(&[Keyword::Trample, Keyword::Haste]), Duration::EndOfTurn)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CYCLE_A_CARD,
        may_become_a_5_4_dinosaur_with_trample_and_haste,
        "Whenever you cycle a card, you may have this enchantment become a 5/4 Dinosaur creature with trample and haste in addition to its other types until end of turn.",
    )],
    ..oracle::REPTILIAN_REFLECTION
};
