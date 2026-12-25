use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent may choose that for each 1 damage that would be dealt to you until your next upkeep, you remove an echo counter
/// from this enchantment instead" (CR 614.1a): the opponent's yes or no, asked as the upkeep ability resolves.
static ECHO_CHOICE: Question = Question::new("EchoCounters", "let damage dealt to you remove echo counters instead?", "", "Yes", "No").no_default();

/// "... damage that would be dealt to you": the damage's target is the enchantment's controller. It is replaced also once the
/// enchantment has no echo counters left or has left the battlefield (the rulings, 2004-10-04).
fn dealt_to_you(_: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.target == Target::Player(asker.controller))
}

/// "... instead" (CR 614.1a, 614.6): none of the damage is dealt, whether or not there is a counter to remove for each 1 of it.
fn no_damage_instead(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount = 0;
    }
}

/// "For each 1 damage ... you remove an echo counter from this enchantment" (CR 122.1): as many as the damage would have been, of
/// every source that would deal it at once, or as many as there are.
fn remove_an_echo_counter_for_each(_: &mut dyn Game, _: &Asker, source: ObjectId, damage: &[Replaced]) -> Vec<Together> {
    let count = damage.iter().map(|r| if let Proposal::Damage(d) = r.before { d.amount } else { 0 }).sum();
    vec![Together::RemoveCounters { from: source, kind: CounterKind::Echo, count }]
}

/// "At the beginning of your upkeep, sacrifice this enchantment if there are no echo counters on it. Otherwise, target opponent may
/// choose that ..." (CR 603.2): with none, it is sacrificed; otherwise the targeted opponent decides, and on yes the replacement
/// lasts until the enchantment's controller's next upkeep (CR 611.2a).
fn echo_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.state().obj(item.object).counters(CounterKind::Echo) == 0 {
        return effects::sacrifice_self(g, item);
    }
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let choice = g.ask(opponent, RequestKind::May { source: item.object, purpose: Purpose::Ask(&ECHO_CHOICE) })?;
    if choice == Answer::Yes {
        g.add_player_effect(
            item.controller,
            item.object,
            EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None },
            Duration::UntilNextStepOf { step: Step::Upkeep, player: Some(item.controller) },
        );
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::Echo as usize }>),
    loss_rules: &[statics::you_cant_lose_from_life],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        echo_upkeep,
        "At the beginning of your upkeep, sacrifice this enchantment if there are no echo counters on it. Otherwise, target opponent may choose that for each 1 damage that would be dealt to you until your next upkeep, you remove an echo counter from this enchantment instead.",
    )
    .targets(&[targets::OPPONENT])],
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, dealt_to_you, no_damage_instead, "remove an echo counter instead")
        .then(remove_an_echo_counter_for_each)
        .text("For each 1 damage that would be dealt to you until your next upkeep, you remove an echo counter from this enchantment instead.")],
    ..oracle::SOUL_ECHO
};
