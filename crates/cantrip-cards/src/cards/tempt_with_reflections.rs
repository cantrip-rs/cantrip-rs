use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tempting_offer};
use cantrip_oracle as oracle;

/// "Each opponent may create a token that's a copy of that creature."
const OFFER: Question = Question::new("CreateToken", "create a token that's a copy of that creature?", "A copy of the target creature", "Create a copy", "Don't");

/// "Choose target creature you control. Create a token that's a copy of that creature. Each opponent may create a token that's a
/// copy of that creature. For each opponent who does, create a token that's a copy of that creature." Once every opponent has
/// decided, the copies of those who accepted are created together (ruling 2013-10-17); the controller then creates one more for
/// each of them, one after another. With the target gone the spell does not resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    g.create_token_copies(creature, you, 1)?;
    let accepted = tempting_offer::accepting_opponents(g, you, |g, opponent| effects::ask_may(g, opponent, item.object, Purpose::Ask(&OFFER)))?;
    let copies: Vec<(Copiable, PlayerId)> = accepted.iter().map(|&opponent| (g.copiable_values(creature), opponent)).collect();
    g.create_token_copies_together(&copies)?;
    for _ in &accepted {
        g.create_token_copies(creature, you, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], effect), ..oracle::TEMPT_WITH_REFLECTIONS };
