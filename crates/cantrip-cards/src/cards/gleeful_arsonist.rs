use cantrip_api::*;
use cantrip_mechanics::{fight, triggers, undying};
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a noncreature spell, this creature deals damage equal to its power to that player." (CR 120.3,
/// 608.2h): the trigger's subject is the player who cast the spell; the power is read as the ability resolves, or as the creature
/// last existed on the battlefield when it is gone (the 2024-09-20 ruling).
fn arsonist_deals_damage_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let power = fight::damage_equal_to_power(g, item.object);
    g.damage(item.object, Target::Player(player), power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_noncreature_spell),
            arsonist_deals_damage_equal_to_its_power,
            "Whenever an opponent casts a noncreature spell, this creature deals damage equal to its power to that player.",
        ),
        undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"),
    ],
    ..oracle::GLEEFUL_ARSONIST
};
