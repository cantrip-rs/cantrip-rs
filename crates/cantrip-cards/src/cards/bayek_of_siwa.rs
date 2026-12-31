use cantrip_api::*;
use cantrip_mechanics::{disguise, statics, triggers};
use cantrip_oracle as oracle;

/// "During your turn, other historic creatures you control" (CR 700.6, 613.1f): while Bayek's controller is the active player,
/// every other creature of theirs that is historic as the earlier layers made it.
fn other_historic_creatures_you_control_during_your_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().turn.active == q.state().obj(source).controller
        && statics::other_creatures_you_control(q, source, affected, so_far)
        && triggers::is_historic_chars(so_far)
}

/// Double strike is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    ways: &[disguise::way(Cost::mana(mana("{1}{R}{W}")), "Disguise {1}{R}{W}")],
    statics: &[static_ability(
        Layer::Ability,
        other_historic_creatures_you_control_during_your_turn,
        statics::have_double_strike,
        "During your turn, other historic creatures you control have double strike.",
    )],
    ..oracle::BAYEK_OF_SIWA
};
