use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers};
use cantrip_oracle as oracle;

const SACRIFICE: Question =
    Question::new("SacrificeToGainControl", "sacrifice this creature to gain control of that creature?", "", "Sacrifice", "Don't");

/// "You may sacrifice it. If you do, gain control of target creature that player controls." (CR 608.2c-d, 611.2a, 701.21a): not offered
/// if you can't sacrifice it, and the control has no end.
fn entrance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if g.can_sacrifice(you, item.object)
        && effects::ask_may(g, you, item.object, Purpose::Ask(&SACRIFICE))?
        && !g.sacrifice(you, &[item.object]).is_empty()
    {
        g.end_sentence();
        g.gain_control(item.object, creature, you, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{U}{U}")), "Morph {U}{U}")],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        entrance,
        "Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, gain control of target creature that player controls.",
    )
    .targets(&[target(targets::creature_that_player_controls)])],
    ..oracle::RIPTIDE_ENTRANCER
};
