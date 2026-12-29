use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, Wizards you control gain \"{T}: Counter target spell.\"" (CR 611.2c, 613.1f): the Wizards you control as this
/// resolves and no others, each with the card's delayed ability 0. A creature that came under your control this turn can't yet pay
/// the {T} (CR 302.6).
fn wizards_you_control_gain_the_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let wizard = g.words(item.object).subtype(Subtype::Wizard);
    let wizards: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(wizard)).collect();
    instruction(g, |g| {
        for id in wizards {
            g.add_effect(item.object, id, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], wizards_you_control_gain_the_ability),
    delayed: &[ability(TAP, effects::counter_first_target, "{T}: Counter target spell.").targets(&[targets::SPELL])],
    ..oracle::PSYCHIC_TRANCE
};
