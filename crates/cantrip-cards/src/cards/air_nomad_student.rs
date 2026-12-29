use cantrip_api::*;
use cantrip_mechanics::{effects::plus_one_counter_on_this, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "if this creature didn't attack this turn" is an intervening "if" (CR 603.4): checked when the end step begins and again
/// when the ability resolves. An attack earlier in the turn is what it asks about, not an attack on some earlier turn.
fn didnt_attack(q: &dyn Query, asker: &Asker) -> bool {
    !q.history().attacked_this_turn(asker.source)
}

/// "At the beginning of your end step, if this creature didn't attack this turn, put a +1/+1 counter on it." Only the
/// controller's own end step triggers it (CR 513.1), so an opponent's end step adds nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_END_STEP, plus_one_counter_on_this,
        "At the beginning of your end step, if this creature didn't attack this turn, put a +1/+1 counter on it.")
        .condition(didnt_attack)],
    ..oracle::AIR_NOMAD_STUDENT
};
