use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature an opponent controls with power less than or equal to The Master's power" (CR 115.1, 208.1, 608.2b): both powers as
/// they are when the target is chosen and again as the ability resolves, The Master's as it last was if he has left (CR 608.2h).
fn opponents_creature_with_no_more_power(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_AN_OPPONENT_CONTROLS.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if targets::power_or_last_known(q, id) <= targets::power_or_last_known(q, asker.source))
}

/// "[It] gains skulk until end of turn. Goad it." (CR 611.2a, 702.118a, 701.15a)
fn skulk_and_goad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Skulk);
    g.end_sentence();
    goad::goad(g, item, creature);
    Ok(())
}

/// "Whenever a creature with skulk deals combat damage to one of your opponents" (CR 510.2, 603.2): with skulk as it deals the damage,
/// whoever controls it.
fn creature_with_skulk_deals_combat_damage_to_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_deals_combat_damage_to_one_of_your_opponents(q, me, event)
        .filter(|fired| fired.subject.object().is_some_and(|creature| q.chars(creature).has(Keyword::Skulk)))
}

fn counter_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{T}"),
            skulk_and_goad,
            "{T}: Target creature an opponent controls with power less than or equal to The Master's power gains skulk until end of turn. Goad it. (A creature with skulk can't be blocked by creatures with greater power.)",
        )
        .targets(&[target(opponents_creature_with_no_more_power)]),
        triggered(
            when_asked(EventMask::DAMAGE, creature_with_skulk_deals_combat_damage_to_an_opponent),
            counter_and_draw,
            "Whenever a creature with skulk deals combat damage to one of your opponents, put a +1/+1 counter on The Master and draw a card.",
        ),
    ],
    ..oracle::THE_MASTER_MESMERIST
};
