use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "if you control three or more tokens" (CR 603.4): an intervening "if", asked as the attack is declared and again as it resolves.
/// Tokens are permanents (CR 111.1), so the count is over the permanents its controller controls.
fn you_control_three_tokens(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().filter(|&id| q.obj(id).token).count() >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::this_gets_and_gains_first_strike::<2, 0>,
        "Whenever this creature attacks, if you control three or more tokens, this creature gets +2/+0 and gains first strike until end of turn.",
    )
    .condition(you_control_three_tokens)],
    ..oracle::SANCTUARY_RAPTOR
};
