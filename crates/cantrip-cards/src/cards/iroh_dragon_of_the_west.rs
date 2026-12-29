use cantrip_api::*;
use cantrip_mechanics::{firebending, mentor, triggers};
use cantrip_oracle as oracle;

/// "Each creature you control with a counter on it gains firebending 2 until end of turn." (CR 122.1, 611.2c, 702.189a): counters of
/// any kind; the creatures that have one as this resolves each get the card's delayed ability 0 and keep it though the counter
/// goes.
fn grant_firebending(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.ability.card;
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.obj(id).has_counters())
        .collect();
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mentor::MENTOR,
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            grant_firebending,
            "At the beginning of combat on your turn, each creature you control with a counter on it gains firebending 2 until end of turn.",
        ),
    ],
    // The granted ability (the card's delayed ability 0).
    delayed: &[firebending::trigger::<2>("Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)")],
    ..oracle::IROH_DRAGON_OF_THE_WEST
};
