use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("AddEightRed", "add {R}{R}{R}{R}{R}{R}{R}{R}?", "Chosen as the ability resolves", "Add eight {R}", "Don't");

/// "Target creature gains trample until end of turn. If this is the third time this ability has resolved this turn, you may add
/// {R}{R}{R}{R}{R}{R}{R}{R}.": this turn's history counts the resolutions of this ability before this
/// one; two before make it the third. The "may" is asked only then, as it resolves. An activation that fizzles for want of a legal
/// target does not resolve, so is not counted. This ability targets, so it is not a mana ability (CR 605.1a).
fn trample_and_maybe_add_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
    g.end_sentence();
    if g.history().resolutions(item) == 2 && ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.add_mana(item.controller, Mana::R, 8);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), trample_and_maybe_add_mana, "{2}: Target creature gains trample until end of turn. If this is the third time this ability has resolved this turn, you may add {R}{R}{R}{R}{R}{R}{R}{R}.")
        .targets(&[targets::CREATURE]).produces_mana()],
    ..oracle::SOULBRIGHT_FLAMEKIN
};
