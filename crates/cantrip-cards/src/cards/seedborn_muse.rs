use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Untap all permanents you control during each other player's untap step" (CR 502.3, 611.3a): every permanent its
/// controller controls untaps in each other player's untap step, at the same time as that player's permanents, and
/// no one chooses what untaps (the 2007-07-15 ruling). An effect that says a permanent doesn't untap during its
/// controller's untap step doesn't stop it here (the 2004-10-04 ruling): the step being run is another player's.
fn permanents_you_control(q: &dyn Query, asker: &Asker, object: ObjectId) -> bool {
    q.obj(object).controller == asker.controller
}

pub static CARD: CardDef = CardDef {
    untap_in_others_untap_steps: &[permanents_you_control],
    ..oracle::SEEDBORN_MUSE
};
