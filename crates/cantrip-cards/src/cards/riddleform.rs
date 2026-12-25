use cantrip_api::*;
use cantrip_mechanics::effects::{ask_may, becomes_creature_in_addition, scry, CreatureForm};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "Animate",
    "have this enchantment become a 3/3 Sphinx creature with flying until end of turn?",
    "Chosen as the ability resolves",
    "Become a creature",
    "Don't",
);

/// "You may have this enchantment become a 3/3 Sphinx creature with flying in addition to its other types until end of
/// turn" (CR 205.1b, 608.2d).
fn may_become_a_3_3_sphinx_with_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        becomes_creature_in_addition(g, item, &CreatureForm::new(3, 3, &[Subtype::Sphinx]).with(&[Keyword::Flying]), Duration::EndOfTurn)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            may_become_a_3_3_sphinx_with_flying,
            "Whenever you cast a noncreature spell, you may have this enchantment become a 3/3 Sphinx creature with flying in addition to its other types until end of turn.",
        ),
        ability(cost("{2}{U}"), |g, item| scry(g, item, 1), "{2}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
    ],
    ..oracle::RIDDLEFORM
};
