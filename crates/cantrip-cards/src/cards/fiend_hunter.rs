use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const EXILE: Question = Question::new("FiendHunterExile", "exile that creature?", "It returns when this creature leaves the battlefield", "Exile it", "Don't exile");

/// "You may exile another target creature." The exile is for good, linked with this creature (CR 607.2a), and not "until" it
/// leaves (CR 610.3): if this creature left before the ability resolved, the creature is still exiled and nothing returns it.
fn exile_another_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else {
        return Ok(());
    };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXILE))? {
        return Ok(());
    }
    g.exile_with(&[creature], g.linked(item), false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, exile_another_creature, "When this creature enters, you may exile another target creature.")
            .targets(&[targets::OTHER_CREATURE]),
        triggered(
            triggers::THIS_LEAVES,
            effects::return_exiled_to_battlefield,
            "When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.",
        ),
    ],
    ..oracle::FIEND_HUNTER
};
