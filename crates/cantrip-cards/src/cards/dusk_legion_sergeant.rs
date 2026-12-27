use cantrip_api::*;
use cantrip_mechanics::persist;
use cantrip_oracle as oracle;

/// "Each nontoken Vampire creature you control gains persist until end of turn." (CR 611.2a, 702.79a): the Vampire
/// creatures are read when the ability resolves, so the Sergeant itself, already sacrificed as the cost, is not among them, and
/// a creature that enters later is not. The word "Vampire" is read through the source's words (CR 205.3), so a changeling counts.
fn each_nontoken_vampire_you_control_gains_persist(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    let vampires: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).has_subtype(vampire) && !g.obj(id).token)
        .collect();
    let this = g.card_id(&CARD);
    instruction(g, |g| {
        for creature in vampires {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "{1}{B}, Sacrifice this creature: Each nontoken Vampire creature you control gains persist until end of turn." (CR 602.2,
/// 611.2a, 702.79a): the sacrifice is the cost, so the grant can answer a removal spell aimed at a Vampire. Persist, the granted
/// ability, is delayed ability number 0.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(SACRIFICE_THIS),
        each_nontoken_vampire_you_control_gains_persist,
        "{1}{B}, Sacrifice this creature: Each nontoken Vampire creature you control gains persist until end of turn.",
    )],
    // The granted ability (the card's delayed ability 0).
    delayed: &[persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)")],
    ..oracle::DUSK_LEGION_SERGEANT
};
