use cantrip_api::*;
use cantrip_mechanics::{effects, persist, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, other creatures you control gain '{T}: This creature deals 2 damage to any target' until end
/// of turn" (CR 611.2c, 613.1f): each other creature its controller controls as the trigger resolves, granted the card's
/// delayed ability 0 (the tap ability below), and no creature that enters later. The granted creature is the ability's
/// source, so the damage is its own (CR 113.7), and its {T} is subject to summoning sickness (CR 302.6).
fn others_gain_damage_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature))
        .collect();
    g.one_instruction(&mut |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            others_gain_damage_ability,
            "When this creature enters, other creatures you control gain \"{T}: This creature deals 2 damage to any target\" until end of turn.",
        ),
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    // The granted ability (the card's delayed ability 0): the creature it is on deals the damage.
    delayed: &[ability(TAP, effects::damage_first_target::<2>, "{T}: This creature deals 2 damage to any target.").targets(&[targets::ANY])],
    ..oracle::FURYSTOKE_GIANT
};
