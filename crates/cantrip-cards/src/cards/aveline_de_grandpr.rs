use cantrip_api::*;
use cantrip_mechanics::{disguise, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with deathtouch deals combat damage to a player" (CR 510.2, 603.2, 702.2): deathtouch as
/// the creature had it as it dealt the damage. About that creature, carrying the damage dealt ("that many").
fn creature_you_control_with_deathtouch_deals_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source: from, amount, .. } = event else { return None };
    if !q.chars(*from).has(Keyword::Deathtouch) {
        return None;
    }
    triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)?;
    Some(Fired { subject: Target::Object(*from), data: [*amount, 0] })
}

/// "Put that many +1/+1 counters on that creature." (CR 608.2h, 400.7): none once it has left the battlefield.
fn that_many_counters_on_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object().filter(|&c| targets::permanent(g, c)) {
        g.add_counters(creature, CounterKind::PlusOne, item.data[0] as i32);
    }
    Ok(())
}

/// Deathtouch is a core keyword.
pub static CARD: CardDef = CardDef {
    ways: &[disguise::way(Cost::mana(mana("{B}{G}")), "Disguise {B}{G}")],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_you_control_with_deathtouch_deals_combat_damage),
        that_many_counters_on_that_creature,
        "Whenever a creature you control with deathtouch deals combat damage to a player, put that many +1/+1 counters on that creature.",
    )],
    ..oracle::AVELINE_DE_GRANDPR
};
