use cantrip_api::*;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, each player rolls a d20. If one or more opponents had the highest result, this creature
/// can't attack those players or planeswalkers they control this combat." The players roll at one time (CR 608.2e, 101.4). The highest
/// result is over every player, you included, so an opponent who ties with you for it had the highest result, and if you alone had
/// it no opponent is named.
fn roll_for_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.controller;
    let this = item.object;
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let rolled = g.roll_die_each(&players, 20);
    let rolls: Vec<(PlayerId, i32)> = players.into_iter().zip(rolled).map(|(p, roll)| (p, roll.result)).collect();
    let highest = rolls.iter().map(|&(_, r)| r).max().unwrap_or(0);
    // "this creature can't attack those players" is one instruction over every player it names (CR 608.2c).
    instruction(g, |g| {
        for (p, r) in rolls {
            if p != me && r == highest {
                g.add_effect(this, this, EffectKind::CantAttackPlayer { player: p, planeswalkers: true, battles: false }, Duration::EndOfCombat);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        roll_for_each_player,
        "At the beginning of combat on your turn, each player rolls a d20. If one or more opponents had the highest result, this creature can't attack those players or planeswalkers they control this combat.",
    )],
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    ..oracle::CHAOS_DRAGON
};
