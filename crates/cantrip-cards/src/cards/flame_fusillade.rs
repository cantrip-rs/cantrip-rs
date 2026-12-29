use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, permanents you control gain '{T}: This permanent deals 1 damage to any target.'" (CR 611.2c, 613.1f):
/// each permanent its controller controls as the spell resolves, and none that arrives later, gains the card's delayed ability
/// 0. The permanent is the ability's source, and its {T} is subject to summoning sickness for a creature (CR 302.6).
fn gain_the_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = g.permanents_of(item.controller);
    g.one_instruction(&mut |g| {
        for &permanent in &permanents {
            g.add_effect(item.object, permanent, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_the_ability),
    delayed: &[ability(TAP, effects::damage_first_target::<1>, "{T}: This permanent deals 1 damage to any target.").targets(&[targets::ANY])],
    ..oracle::FLAME_FUSILLADE
};
