use cantrip_api::*;
use cantrip_mechanics::{effects, kicker::was_kicked, triggers};
use cantrip_oracle as oracle;

/// "Each player loses half their life, rounded up" (CR 107.1a, 119.3, 101.4): all at once, each half of the life its player has.
fn each_player_loses_half(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    effects::each_loses_half_their_life(g, &players);
    Ok(())
}

/// "Power and toughness are each equal to 20 minus the highest life total among players" (CR 604.3, 613.4a): in every zone, below
/// zero when a life total is above 20 (CR 107.1b).
fn twenty_minus_the_highest_life(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let highest = state.apnap().map(|p| state.player(p).life).max().unwrap_or(0);
    chars.power = Some(20 - highest);
    chars.toughness = Some(20 - highest);
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{4}{B}")),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        each_player_loses_half,
        "When you cast this spell, if it was kicked, each player loses half their life, rounded up.",
    )
    .condition(was_kicked)],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        twenty_minus_the_highest_life,
        "Scourge of the Skyclaves's power and toughness are each equal to 20 minus the highest life total among players.",
    )
    .lost_pt(0, 0)],
    ..oracle::SCOURGE_OF_THE_SKYCLAVES
};
