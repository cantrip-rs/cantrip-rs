use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets, triggers};
use cantrip_oracle as oracle;

static FIGHTS_IF_A_CREATURE: CardDef = CardDef {
    name: "Token copy exception (fights as it enters if it's a creature)",
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        fight::this_fights_first_target,
        "When this token enters, if it's a creature, it fights up to one target creature you don't control.",
    )
    .condition(effects::this_is_a_creature)
    .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()])],
    ..CardDef::BLANK
};

fn create_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let mut values = g.copiable_values(permanent);
    let spent = &g.obj(item.object).spent;
    if spent.get(Mana::R) > 0 && spent.get(Mana::G) > 0 {
        values = values.with_ability(AbilityRef { card: g.card_id(&FIGHTS_IF_A_CREATURE), index: 0 });
    }
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

/// "Create a token that's a copy of target permanent. If {R}{G} was spent to cast this spell, instead create a token that's a copy of
/// that permanent, except the token has 'When this token enters, if it's a creature, it fights up to one target creature you don't
/// control.'" (CR 707.2, 707.9a, 601.2h): what matters is the mana spent, so a copy of this spell, for which none was, makes the plain
/// copy. The ability is copiable, and asks whether the token is a creature as it enters and again as it resolves (CR 603.4).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], create_a_copy),
    ..oracle::MYTHOS_OF_ILLUNA
};

pub static EXTRA: &[&CardDef] = &[&FIGHTS_IF_A_CREATURE];
