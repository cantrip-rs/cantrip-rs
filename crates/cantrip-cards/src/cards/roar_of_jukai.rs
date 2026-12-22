use cantrip_api::*;
use cantrip_mechanics::{choose, effects, lands::sub, statics};
use cantrip_oracle as oracle;

/// How much life the opponent gains.
const LIFE: i32 = 5;

/// The payer's opponents who can gain life: a player who can't can't be chosen for it, and with none the cost can't be paid
/// (CR 119.7).
fn can_gain(q: &dyn Query, payer: PlayerId) -> Vec<PlayerId> {
    q.state().opponents(payer).filter(|&p| q.can_gain_life(p)).collect()
}

/// "An opponent gains 5 life" as a cost (CR 118.3), as many times as its number: the payer chooses the opponent, where more than
/// one could.
static AN_OPPONENT_GAINS_LIFE: pay::PayRule = pay::PayRule {
    does: pay::Does::NOTHING.adding(),
    able: |q, p| !can_gain(q, p.asker.controller).is_empty(),
    pay: |g, p, _| {
        let payer = p.asker.controller;
        for _ in 0..p.n {
            let candidates = can_gain(g, payer);
            let opponent = match candidates.as_slice() {
                [only] => Some(*only),
                _ => choose::player(g, payer, p.asker.source, candidates, "GainLife", LIFE as u32)?,
            };
            let Some(opponent) = opponent else { return Ok(None) };
            g.gain_life(opponent, LIFE);
        }
        Ok(Some(Vec::new()))
    },
    words: |_, _| "An opponent gains 5 life".into(),
    ..pay::PayRule::NOTHING
};

/// "If you control a Forest, each blocked creature gets +2/+2 until end of turn." (CR 509.1h, 611.2c): the Forest is looked for
/// as the text is carried out (CR 608.2c), and the creatures blocked then get it, whoever controls them.
fn roar(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if statics::you_control_a::<{ sub(Subtype::Forest) }>(g, &g.item_asker(item, item.controller)) {
        effects::pump_creatures_where(g, item.object, |g, id| g.is_blocked(id), 2, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], roar),
    splice: Some(Splice::onto_arcane(part(&AN_OPPONENT_GAINS_LIFE, 1))),
    ..oracle::ROAR_OF_JUKAI
};
