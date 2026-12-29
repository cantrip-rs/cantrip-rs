use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "RemoveQuestCounters",
    "remove three quest counters?",
    "When you do, put a +1/+1 counter on each creature you control and they gain vigilance until end of turn",
    "Remove three",
    "Don't",
);

/// "Whenever Overseer of Vault 76 or another creature you control with power 3 or less enters" (CR 603.6a): itself whatever its
/// power, any other one you control with power 3 or less as it enters.
fn this_or_another_small_creature_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event)
        .or_else(|| triggers::another_creature_you_control_with_power_between_enters::<{ i32::MIN }, 3>(q, me, event))
}

/// "Put a quest counter on Overseer of Vault 76." (CR 122.1).
fn quest_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Quest, 1);
    Ok(())
}

/// "You may remove three quest counters from among permanents you control. When you do, ..." (CR 118.3, 603.12): exactly three,
/// paid as this resolves (the ruling); a player with fewer is not asked.
fn may_remove_three_quest_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let payment = remove_kind_counters_among(CounterKind::Quest, 3, targets::filters::any);
    if g.may_pay(g.item_asker(item, you), item.object, payment, &ASK)? {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, you, AbilityRef::delayed(this, 0), Target::None);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_small_creature_enters),
            quest_counter,
            "First Contact \u{2014} Whenever Overseer of Vault 76 or another creature you control with power 3 or less enters, put a quest counter on Overseer of Vault 76.",
        ),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            may_remove_three_quest_counters,
            "At the beginning of combat on your turn, you may remove three quest counters from among permanents you control. When you do, put a +1/+1 counter on each creature you control and they gain vigilance until end of turn.",
        ),
    ],
    delayed: &[delayed_trigger(
        effects::plus_one_counter_on_each_creature_you_control_which_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Vigilance]).0 }>,
        "When you do, put a +1/+1 counter on each creature you control and they gain vigilance until end of turn.",
    )],
    ..oracle::OVERSEER_OF_VAULT_76
};
