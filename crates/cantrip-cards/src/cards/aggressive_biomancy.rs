use cantrip_api::*;
use cantrip_mechanics::{fight, targets, triggers};
use cantrip_oracle as oracle;

static FIGHTS_AS_IT_ENTERS: CardDef = CardDef {
    name: "Token copy exception (fights as it enters)",
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        fight::this_fights_first_target,
        "When this token enters, it fights up to one target creature you don't control.",
    )
    .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()])],
    ..CardDef::BLANK
};

fn create_x_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let exception = AbilityRef { card: g.card_id(&FIGHTS_AS_IT_ENTERS), index: 0 };
    let values = g.copiable_values(creature).with_ability(exception);
    g.create_token_copies_of(values, item.controller, u32::from(item.x))?;
    Ok(())
}

/// "Create X tokens that are copies of target creature you control, except they have 'When this token enters, it fights up to one target
/// creature you don't control.'" (CR 707.2, 707.9a): the ability is one of the copiable values, so a copy of such a token has it too.
/// Each token triggers for itself, and the one that fights is the token (CR 701.14a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], create_x_copies),
    ..oracle::AGGRESSIVE_BIOMANCY
};

pub static EXTRA: &[&CardDef] = &[&FIGHTS_AS_IT_ENTERS];
