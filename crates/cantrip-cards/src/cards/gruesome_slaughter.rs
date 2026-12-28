use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, colorless creatures you control gain '{T}: This creature deals damage equal to its power to target
/// creature.'" (CR 611.2c, 613.1f): the colorless creatures the controller has as this resolves, and no creature that becomes
/// colorless or enters later; a creature that stops being colorless keeps the ability. The creature is the source of the
/// ability it has, so the damage and the {T} are its own (CR 113.7, 302.6).
fn colorless_creatures_gain_the_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.colors.is_empty()
        })
        .collect();
    g.one_instruction(&mut |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], colorless_creatures_gain_the_ability),
    // The granted ability (the card's delayed ability 0).
    delayed: &[ability(TAP, fight::this_deals_its_power_to_first_target, "{T}: This creature deals damage equal to its power to target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::GRUESOME_SLAUGHTER
};
