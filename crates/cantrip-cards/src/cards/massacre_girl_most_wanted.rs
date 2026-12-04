use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Massacre Girl deals 1 damage to target opponent and you gain 1 life." One target; if it is illegal the whole
/// ability does nothing (CR 608.2b).
fn damage_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = targets::player(g, item, 0) {
        g.damage(item.object, Target::Player(opponent), 1);
    }
    g.gain_life(item.controller, 1);
    Ok(())
}

/// "Whenever an opponent is dealt noncombat damage" (CR 120.3, 603.2c): any source's, to any opponent of the ability's
/// controller. The noncombat damage one opponent is dealt at once is one trigger, however many sources dealt it; two
/// opponents dealt damage at once are two (`when_dealt_damage`).
fn noncombat_damage_to_an_opponent(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    !dealt.combat && matches!(dealt.target, Target::Player(player) if q.state().opponents(me.controller).any(|o| o == player))
}

fn add_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.is_on_battlefield(item.object) {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Another creature or planeswalker you control" (CR 700.4, 603.10a): judged as it last was on the battlefield, under the
        // controller it last had, and never Massacre Girl herself.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_types_you_control_dies::<{ triggers::types::CREATURE_OR_PLANESWALKER }>),
            damage_and_gain,
            "Whenever another creature or planeswalker you control dies, Massacre Girl deals 1 damage to target opponent and you gain 1 life.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(
            when_dealt_damage(noncombat_damage_to_an_opponent),
            add_counter,
            "Whenever an opponent is dealt noncombat damage, put a +1/+1 counter on Massacre Girl.",
        ),
    ],
    ..oracle::MASSACRE_GIRL_MOST_WANTED
};
