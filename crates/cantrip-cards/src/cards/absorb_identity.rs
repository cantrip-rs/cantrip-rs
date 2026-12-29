use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets};
use cantrip_oracle as oracle;

/// "You may have Shapeshifters you control become copies of that creature until end of turn." (CR 608.2d, 707.2): asked only when
/// the caster controls a Shapeshifter.
const BECOME_COPIES: Question = Question::new(
    "AbsorbIdentityBecomeCopies",
    "have your Shapeshifters become copies of that creature until end of turn?",
    "They take its copiable values as it was when it returned",
    "Become copies",
    "Don't",
);

/// "Return target creature to its owner's hand. You may have Shapeshifters you control become copies of that creature until end
/// of turn." (CR 400.3, 608.2h, 707.2, 611.2c): the copiable values are those the creature last had on the battlefield, so they are
/// taken before it moves. A Shapeshifter is any permanent with that subtype, a creature or not (CR 109.2), and either all of them
/// become copies or none does (the ruling).
fn return_it_then_may_copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let copied = g.copiable_values(creature);
    g.return_to_hand(&[creature]);
    g.end_sentence();
    let word = g.words(item.object).subtype(Subtype::Shapeshifter);
    let shapeshifters: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(word)).collect();
    if !shapeshifters.is_empty() && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&BECOME_COPIES))? {
        copy::become_copies(g, item.object, &shapeshifters, copied, copied, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], return_it_then_may_copy_it), ..oracle::ABSORB_IDENTITY };
