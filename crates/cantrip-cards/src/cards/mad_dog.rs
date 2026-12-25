use cantrip_api::*;
use cantrip_mechanics::{effects, history::came_under_control_this_turn, triggers};
use cantrip_oracle as oracle;

/// "If this creature didn't attack or come under your control this turn" (CR 603.4): an intervening "if", so both halves are tested
/// when the end step trigger would fire and again as it resolves. An effect that gave the Dog to its controller this turn counts as
/// well as its entering.
fn didnt_attack_or_come_under_your_control_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    !q.history().attacked_this_turn(asker.source) && !came_under_control_this_turn(q.history(), asker.source, asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::sacrifice_self,
        "At the beginning of your end step, if this creature didn't attack or come under your control this turn, sacrifice it.",
    )
    .condition(didnt_attack_or_come_under_your_control_this_turn)],
    ..oracle::MAD_DOG
};
