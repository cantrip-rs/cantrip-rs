use cantrip_api::*;
use cantrip_mechanics::{lands::sub, statics};
use cantrip_oracle as oracle;

fn each_other_player(q: &dyn Query, payer: PlayerId) -> Vec<PlayerId> {
    q.state().opponents(payer).collect()
}

/// "You may have each other player gain N life" as a cost (CR 118.9, 119.7), N the part's number: every one of them must be able to
/// gain life, and they gain it at once.
static EACH_OTHER_PLAYER_GAINS_LIFE: pay::PayRule = pay::PayRule {
    does: pay::Does::NOTHING.adding(),
    able: |q, p| each_other_player(q, p.asker.controller).into_iter().all(|other| q.can_gain_life(other)),
    pay: |g, p, _| {
        let gains: Vec<Together> =
            each_other_player(g, p.asker.controller).into_iter().map(|player| Together::Life { player, amount: p.n as i32 }).collect();
        g.together(&gains);
        Ok(Some(Vec::new()))
    },
    words: |_, p| format!("Each other player gains {} life", p.n),
    ..pay::PayRule::NOTHING
};

pub static CARD: CardDef = CardDef {
    ways: &[way(part(&EACH_OTHER_PLAYER_GAINS_LIFE, 5), ZoneKind::Hand, "Have each other player gain 5 life")
        .condition(statics::you_control_a::<{ sub(Subtype::Forest) }>)],
    ..oracle::SKYSHROUD_CUTTER
};
