use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Only your opponents may activate this ability" (CR 602.2): the opponents of this creature's controller, not of its owner.
fn your_opponents(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    q.state().opponents(asker.controller).any(|opponent| opponent == player)
}

/// "Draw a card. Gain control of this creature and put a -1/-1 counter on it." (CR 608.2c, 611.2a): "you" is the player who
/// activated the ability, and the control has no end.
fn nab(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.end_sentence();
    instruction(g, |g| {
        g.gain_control(item.object, item.object, item.controller, Duration::Indefinite);
        g.add_counters(item.object, CounterKind::MinusOne, 1);
    });
    Ok(())
}

/// "If it had one or more -1/-1 counters on it" (CR 603.4, 603.10a), as it last was on the battlefield.
fn had_a_counter(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::MinusOne) > 0
}

/// "Its owner draws that many cards and each other player loses that much life." (CR 108.3, 608.2h).
fn owner_draws_others_lose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goat = g.obj(item.object);
    let (owner, count) = (goat.owner, goat.counters(CounterKind::MinusOne));
    g.draw(owner, count as u32);
    let losses: Vec<(PlayerId, i32)> = g.state().apnap().filter(|&player| player != owner).map(|player| (player, count as i32)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}"),
            nab,
            "{1}: Draw a card. Gain control of this creature and put a -1/-1 counter on it. Only your opponents may activate this ability and only as a sorcery.",
        )
        .activated_by(your_opponents)
        .sorcery_speed(),
        triggered(
            triggers::THIS_DIES,
            owner_draws_others_lose,
            "When this creature dies, if it had one or more -1/-1 counters on it, its owner draws that many cards and each other player loses that much life.",
        )
        .condition(had_a_counter),
    ],
    ..oracle::OFT_NABBED_GOAT
};
