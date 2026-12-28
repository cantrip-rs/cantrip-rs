use cantrip_api::*;
use cantrip_mechanics::{fight, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a Monster Role token attached to target creature you control. When you do, that creature fights up to one target creature
/// you don't control." The Role is attached by the effect, not targeted; one that could not enchant the creature is not created
/// (CR 303.4i). The second sentence is a reflexive triggered ability (CR 603.12) that triggers once for each Monster Role created
/// (CR 603.12a; the 2024-06-07 ruling on Ajani, Nacatl Avenger), carrying the creature as its subject; the first
/// sentence does nothing if its target is no longer legal (CR 608.2b).
fn create_monster_role(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let made = tokens::create_role(g, &tokens::MONSTER_ROLE, item.controller, creature)?;
    let this = g.card_id(&CARD);
    for _ in tokens::made_as_asked(g, &made, &tokens::MONSTER_ROLE) {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::Object(creature));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], create_monster_role),
    delayed: &[delayed_trigger(fight::that_creature_fights_first_target, "When you do, that creature fights up to one target creature you don't control.")
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()])],
    ..oracle::CURSE_OF_THE_WEREFOX
};

pub static EXTRA: &[&CardDef] = &[&tokens::MONSTER_ROLE];
