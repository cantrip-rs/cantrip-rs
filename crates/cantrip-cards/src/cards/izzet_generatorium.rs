use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "If you would get one or more {E}" (CR 107.14, 122.1): in one placement, whoever gives them.
fn you_would_get_energy(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::PlayerCounters(c) if c.player == asker.controller && c.energy > 0)
}

fn plus_one_energy(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::PlayerCounters(c) = proposal {
        c.energy += 1;
    }
}

/// "Activate only if you've paid or lost four or more {E} this turn." (CR 602.5b): all of the turn's payments and losses together,
/// before this was on the battlefield too.
fn paid_or_lost_four_energy_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let gone: u32 = q
        .history()
        .select(EventQuery::kind(EventMask::PLAYER_COUNTERS_REMOVED).this_turn().player(asker.controller))
        .map(|r| match r.event {
            Event::PlayerCountersRemoved { kind: PlayerCounter::Energy, amount, .. } => amount,
            _ => 0,
        })
        .sum();
    gone >= 4
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(ReplacementKind::Counters, you_would_get_energy, plus_one_energy, "you get that many plus one {E} instead")],
    abilities: &[ability(TAP, |g, item| effects::draw(g, item, 1), "{T}: Draw a card. Activate only if you've paid or lost four or more {E} this turn.")
        .condition(paid_or_lost_four_energy_this_turn)],
    ..oracle::IZZET_GENERATORIUM
};
