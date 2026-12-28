use cantrip_api::*;
use cantrip_mechanics::{double, renown, statics, targets, triggers};
use cantrip_oracle as oracle;

const RENOWN: &str = "Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)";

/// "Attacking creatures you control have first strike and renown 1." (CR 613.1f, 702.7, 702.112): one effect in layer 6.
fn have_first_strike_and_renown(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_first_strike(view, source, chars);
    statics::grant_delayed_ability(view, source, chars);
}

/// "Whenever a renowned creature you control deals combat damage to a player" (CR 510.2, 603.2, 702.112b): renowned as it
/// dealt the damage, so the damage that makes it renowned does not count (the ruling). The creature is the subject.
fn a_renowned_creature_you_control_deals_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, .. } = event else { return None };
    if !q.is_renowned(*source) {
        return None;
    }
    triggers::creature_you_control_deals_combat_damage_to_player_about_it(q, me, event)
}

/// "Double the number of +1/+1 counters on it" (CR 701.10e, 608.2h): the counters on that creature as this resolves; nothing
/// if it has left the battlefield.
fn double_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object().filter(|&c| targets::permanent(g, c)) {
        double::counters(g, &[creature], CounterKind::PlusOne);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::attacking_creatures_you_control,
        have_first_strike_and_renown,
        "Attacking creatures you control have first strike and renown 1.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, a_renowned_creature_you_control_deals_combat_damage),
        double_its_counters,
        "Whenever a renowned creature you control deals combat damage to a player, double the number of +1/+1 counters on it.",
    )],
    delayed: &[renown::renown::<1>(RENOWN)],
    ..oracle::ARAGORN_HORNBURG_HERO
};
