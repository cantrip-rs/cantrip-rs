use cantrip_api::*;
use cantrip_mechanics::{effects, haste_until_end_of_turn, protection, targets};
use cantrip_oracle as oracle;

/// "+1: Each opponent loses 2 life and you gain 2 life. Put a corruption counter on up to one other target creature or planeswalker."
fn drain_and_corrupt(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life::<2>(g, item)?;
    g.end_sentence();
    if let Some(permanent) = targets::object(g, item, 0) {
        g.add_counters(permanent, CounterKind::Corruption, 1);
    }
    Ok(())
}

/// "−3: Gain control of target creature or planeswalker until end of turn. Untap it and put a corruption counter on it. It gains haste
/// until end of turn." (CR 613.1b, 611.2a).
fn steal_and_corrupt(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, permanent, item.controller, Duration::EndOfTurn);
    g.end_sentence();
    instruction(g, |g| {
        g.untap(permanent);
        g.add_counters(permanent, CounterKind::Corruption, 1);
    });
    g.end_sentence();
    haste_until_end_of_turn(g, item.object, permanent);
    Ok(())
}

/// "−7: Gain control of each permanent with a corruption counter on it." (CR 611.2a, 611.2c): those that have one as it resolves, all
/// at once, for as long as the game lasts, whether or not Dihada stays.
fn take_the_corrupted(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let corrupted: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.obj(id).counters(CounterKind::Corruption) > 0).collect();
    g.gain_control_of_all(item.object, &corrupted, item.controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            drain_and_corrupt,
            "+1: Each opponent loses 2 life and you gain 2 life. Put a corruption counter on up to one other target creature or planeswalker.",
        )
        .targets(&[targets::ANOTHER_CREATURE_OR_PLANESWALKER.optional()]),
        ability(
            loyalty(-3),
            steal_and_corrupt,
            "\u{2212}3: Gain control of target creature or planeswalker until end of turn. Untap it and put a corruption counter on it. It gains haste until end of turn.",
        )
        .targets(&[targets::CREATURE_OR_PLANESWALKER]),
        ability(loyalty(-7), take_the_corrupted, "\u{2212}7: Gain control of each permanent with a corruption counter on it."),
    ],
    statics: &[protection::from_permanents_with_corruption_counters("Protection from permanents with corruption counters on them")],
    ..oracle::GEYADRONE_DIHADA
};
