use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

fn may_copy_the_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        return Ok(());
    }
    let tokens = g.create_token_copies(creature, item.controller, 1)?;
    delayed::at_end_of_combat_about(g, item, 0, &tokens);
    Ok(())
}

/// Enchant creature (CR 303.4a). The Aura's controller may make a copy of the creature that attacked (CR 707.2), as it last was if it has
/// left (CR 608.2h). The token isn't attacking, and is exiled at end of combat.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT,
        may_copy_the_attacker,
        "Whenever enchanted creature attacks, you may create a token that's a copy of that creature. Exile that token at end of combat.",
    )],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile that token at end of combat.")],
    ..oracle::MIRROR_MOCKERY
};
