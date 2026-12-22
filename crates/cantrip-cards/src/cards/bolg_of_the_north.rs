use cantrip_api::*;
use cantrip_mechanics::amass::amass;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When you do, Bolg deals damage equal to that creature's power to another target creature. If excess damage was dealt this way,
/// amass Goblins X, where X is that excess damage." The damage is dealt by Bolg as he last existed if he has left (CR 608.2h), and
/// the excess is what the damage procedure found after replacement and prevention (CR 120.10), on the creature it really went to.
fn deal_damage_and_amass_the_excess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let target = Target::Object(creature);
    if let Some(result) = g.damage_result(item.object, target, item.x as u32)
        && result.target == target
        && result.excess > 0
    {
        g.end_sentence();
        // A counter count holds at most what the engine's width does (RX-5).
        amass(g, item.controller, item.object, &tokens::GOBLIN_ARMY, Subtype::Goblin, result.excess as i32)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_sacrifice_another_creature_when_you_do_with_its_power,
        "When Bolg enters, you may sacrifice another creature. When you do, Bolg deals damage equal to that creature's power to another target creature. If excess damage was dealt this way, amass Goblins X, where X is that excess damage.",
    )],
    delayed: &[delayed_trigger(
        deal_damage_and_amass_the_excess,
        "When you do, Bolg deals damage equal to that creature's power to another target creature. If excess damage was dealt this way, amass Goblins X, where X is that excess damage.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::BOLG_OF_THE_NORTH
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN_ARMY];
