use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Whenever an opponent is dealt damage" (CR 120.2, 603.2c): any damage, combat or not, from any source, whoever controls it, to
/// an opponent as a player. What several sources deal one opponent at once is one trigger, two opponents dealt damage at once two.
fn to_an_opponent(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Player(player) if q.state().opponents(me.controller).any(|o| o == player))
}

/// "When this creature enters, sacrifice it unless an opponent was dealt damage this turn" (CR 603.4 doesn't apply: the condition
/// doesn't follow the trigger event), so only what has been dealt as the ability resolves counts, before this entered or since. An
/// opponent who has left the game was one (CR 102.2).
fn sacrifice_this_unless_an_opponent_was_dealt_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let dealt = g.history().damage_dealt().any(|d| matches!(d.target, Target::Player(p) if g.state().opponents_ever(you).any(|o| o == p)));
    if !dealt {
        g.sacrifice(you, &[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            sacrifice_this_unless_an_opponent_was_dealt_damage,
            "When this creature enters, sacrifice it unless an opponent was dealt damage this turn.",
        ),
        triggered(
            when_dealt_damage(to_an_opponent),
            |g, item| {
                g.add_counters(item.object, CounterKind::PlusOne, item.matched_damage_amount() as i32);
                Ok(())
            },
            "Whenever an opponent is dealt damage, put that many +1/+1 counters on this creature.",
        )
        .damage_amount(),
    ],
    ..oracle::WAR_ELEMENTAL
};
