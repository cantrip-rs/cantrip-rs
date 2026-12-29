use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

/// "Target permanent an opponent controls with mana value 3 or greater" (CR 115.1, 202.3): the opponent's permanent of the
/// filter, judged as it is chosen and again as the chapter resolves (CR 608.2b).
fn permanent_an_opponent_controls_with_mana_value_three_or_greater(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::PERMANENT_AN_OPPONENT_CONTROLS.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.mana_value(id) >= 3)
}

/// "Noncreature spells your opponents cast cost {2} more to cast" (CR 601.2f): a spell that is not a creature costs two more,
/// for the player the effect names only (the core asks it of no one else's spells).
fn noncreature_spells_cost_two_more(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(id) if !q.chars(id).is(CardType::Creature) => CostDelta::more(2),
        _ => CostDelta::NONE,
    }
}

/// Chapter II: "Noncreature spells your opponents cast cost {2} more to cast until your next turn." (CR 611.2b, 601.2f): one
/// effect on each opponent, each lasting until the controller's next turn begins, whether or not this Saga stays. The effects
/// on every opponent are one instruction ("each opponent", CR 611.2c), judged once all are made.
fn noncreature_spells_your_opponents_cast_cost_two_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
        for opponent in opponents {
            let kind = EffectKind::SpellCostChange { card: item.ability.card, index: 0, player: opponent, value: 0 };
            g.add_player_effect(item.controller, item.object, kind, Duration::UntilNextTurnOf(item.controller));
        }
        Ok(())
    })
}

/// Chapter III: "Return target creature or planeswalker card from your graveyard to the battlefield. Put a +1/+1 counter or a
/// loyalty counter on it." (CR 400.7, 122.6): the card returns under the controller's control if it is still a legal target (CR
/// 608.2b). The kind of counter is chosen once it has entered, and either kind may go on either permanent (ruling 2020-01-24).
fn return_with_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    if !g.is_on_battlefield(returned) {
        return Ok(());
    }
    if let Some(kind) = choose::counter_kind(g, item, &[CounterKind::PlusOne, CounterKind::Loyalty])? {
        g.add_counters(returned, kind, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            effects::exile_first_target,
            "I \u{2014} Exile target permanent an opponent controls with mana value 3 or greater.",
        )
        .targets(&[target(permanent_an_opponent_controls_with_mana_value_three_or_greater)]),
        chapter(
            2,
            noncreature_spells_your_opponents_cast_cost_two_more,
            "II \u{2014} Noncreature spells your opponents cast cost {2} more to cast until your next turn.",
        ),
        chapter(
            3,
            return_with_a_counter,
            "III \u{2014} Return target creature or planeswalker card from your graveyard to the battlefield. Put a +1/+1 counter or a loyalty counter on it.",
        )
        .targets(&[targets::CREATURE_OR_PLANESWALKER_CARD_IN_YOUR_GRAVEYARD]),
    ],
    lasting_cost_changes: &[LastingCostChange {
        text: "Noncreature spells your opponents cast cost {2} more to cast until your next turn.",
        change: noncreature_spells_cost_two_more,
        next: None,
    }],
    ..oracle::ELSPETH_CONQUERS_DEATH
};
