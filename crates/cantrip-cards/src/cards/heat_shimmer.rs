use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// The ability the token has by the copy's exception (CR 707.9a). Not a card anyone plays: a definition for it to be referred to by. A
/// copy of the token has it too.
pub static EXCEPTION: CardDef = CardDef {
    name: "Heat Shimmer (copy exception)",
    abilities: &[triggered(triggers::EACH_END_STEP, effects::exile_this, "At the beginning of the end step, exile this token.")],
    ..CardDef::BLANK
};

/// "Create a token that's a copy of target creature, except it has haste and [the exception's ability]" (CR 707.2, 707.9a).
fn shimmer(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let exception = AbilityRef { card: g.card_id(&EXCEPTION), index: 0 };
    let values = g.copiable_values(creature).with_keyword(Keyword::Haste).with_ability(exception);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], shimmer), ..oracle::HEAT_SHIMMER };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
