use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sorin deals 4 damage to any target. You gain 4 life." (CR 120.3, 119.3)
fn drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, 4, 4)
}

/// "Until end of turn, each Vampire you control gains '{T}: Gain control of target creature.'" (CR 611.2c, 613.1f): the Vampire
/// permanents controlled as it resolves each get the card's delayed ability 0; the control the granted ability gives has no end of its
/// own (CR 611.2a), so it outlasts the turn.
fn grant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = g.card_id(&CARD);
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    let vampires: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(vampire)).collect();
    instruction(g, |g| {
        for id in vampires {
            g.add_effect(item.object, id, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::target_creature_gets::<2, 0>, "+1: Up to one target creature gets +2/+0 until end of turn.")
            .targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-2), drain, "\u{2212}2: Sorin deals 4 damage to any target. You gain 4 life.").targets(&[targets::ANY]),
        ability(loyalty(-8), grant, "\u{2212}8: Until end of turn, each Vampire you control gains \"{T}: Gain control of target creature.\""),
    ],
    delayed: &[ability(TAP, effects::gain_control_of_target, "{T}: Gain control of target creature.").targets(&[targets::CREATURE])],
    ..oracle::SORIN_VAMPIRE_LORD
};
