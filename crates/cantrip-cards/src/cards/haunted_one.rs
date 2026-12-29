use cantrip_api::*;
use cantrip_mechanics::{statics, triggers, undying};
use cantrip_oracle as oracle;

/// "It and other creatures you control that share a creature type with it each get +2/+0 and gain undying until end of turn"
/// (CR 205.3m, 611.2c, 702.93a): the set is fixed as the ability resolves, the types read then - as it last existed if the
/// commander has left (CR 608.2h). "You" is the commander's controller.
fn it_and_its_kin_get_plus_two_and_undying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    let types = g.chars(this).subtypes;
    let mut creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != this && g.chars(id).is(CardType::Creature) && statics::shares_creature_type(types, g.chars(id).subtypes))
        .collect();
    if g.is_on_battlefield(this) {
        creatures.push(this);
    }
    let undying = AbilityRef::delayed(item.ability.card, 1);
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(this, id, EffectKind::Pump(2, 0), Duration::EndOfTurn);
            g.add_effect(this, id, EffectKind::AddAbility(undying), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// The ability is each commander's own, so "you" in it is the commander's controller.
pub static CARD: CardDef = CardDef {
    delayed: &[
        triggered(
            triggers::THIS_BECOMES_TAPPED,
            it_and_its_kin_get_plus_two_and_undying,
            "Whenever this creature becomes tapped, it and other creatures you control that share a creature type with it each get +2/+0 and gain undying until end of turn.",
        ),
        undying::trigger(
            "Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)",
        ),
    ],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Whenever this creature becomes tapped, it and other creatures you control that share a creature type with it each get +2/+0 and gain undying until end of turn.\"",
    )],
    ..oracle::HAUNTED_ONE
};
