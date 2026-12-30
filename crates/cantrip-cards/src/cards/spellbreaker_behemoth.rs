use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creature spells you control with power 5 or greater can't be countered." (CR 101.2, 112.2, 701.6a): a creature spell this creature's
/// controller controls, by the power it has on the stack as something would counter it, one its own characteristic-defining ability
/// gives it included (CR 604.3, the ruling of 2009-05-01 on "*"). Its own cast is covered by the keyword, not this.
fn creature_spell_you_control_with_power_five_or_greater(q: &dyn Query, asker: &Asker, spell: ObjectId) -> bool {
    let chars = q.chars(spell);
    q.controller(spell) == asker.controller && chars.is(CardType::Creature) && chars.power.is_some_and(|power| power >= 5)
}

pub static CARD: CardDef = CardDef {
    uncounterable_spells: &[creature_spell_you_control_with_power_five_or_greater],
    ..oracle::SPELLBREAKER_BEHEMOTH
};
