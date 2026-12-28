use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets, triggers};
use cantrip_oracle as oracle;

const TOKEN: Question = Question::new("Copy", "create a token that's a copy of the target?", "", "Create it", "Don't");
const BECOME: Question = Question::new("BecomeCopy", "have this enchantment become a copy of the target?", "It keeps this ability", "Become a copy", "Keep current form");

/// "If you're the monarch, you may create a token that's a copy of it. If you're not the monarch, you may have this enchantment
/// become a copy of it, except it has this ability." (CR 608.2c, 707.2, 707.9a): the monarch is read as this resolves. The copy
/// lasts, and nothing is asked with no target chosen or an illegal one.
fn copy_it_as_a_token_or_become_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(original) = targets::object(g, item, 0) else { return Ok(()) };
    if g.state().player(item.controller).monarch {
        if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&TOKEN))? {
            copy::create_token_copy_of_target(g, item)?;
        }
    } else if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&BECOME))? {
        let copied = g.copiable_values(original);
        let values = copied.with_ability(item.ability);
        g.become_copy(item.object, item.object, copied, values, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::become_monarch, "When this enchantment enters, you become the monarch."),
        triggered(
            triggers::YOUR_UPKEEP,
            copy_it_as_a_token_or_become_it,
            "At the beginning of your upkeep, choose up to one other target enchantment or artifact. If you're the monarch, you may create a token that's a copy of it. If you're not the monarch, you may have this enchantment become a copy of it, except it has this ability.",
        )
        .targets(&[targets::UP_TO_ONE_OTHER_ARTIFACT_OR_ENCHANTMENT]),
    ],
    ..oracle::COURT_OF_VANTRESS
};
