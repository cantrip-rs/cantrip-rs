use cantrip_api::*;
use cantrip_mechanics::{myriad, statics};
use cantrip_oracle as oracle;

/// "As long as this creature is attacking, it gets +X/+0, where X is the number of lands defending player controls." (CR
/// 508.5, 611.3a, 613.4c): read on every pass, of the player it is attacking, or whose planeswalker or battle it is.
fn power_per_defending_players_lands(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(defending) = q.state().attackers.iter().find(|a| a.id == source).map(|a| a.defending) else { return };
    let lands = q.state().battlefield().iter().filter(|&&id| q.controller(id) == defending && q.chars(id).is(CardType::Land)).count() as i32;
    chars.power = chars.power.map(|power| power + lands);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself_while_attacking,
        power_per_defending_players_lands,
        "As long as this creature is attacking, it gets +X/+0, where X is the number of lands defending player controls.",
    )],
    abilities: &[myriad::TRIGGER],
    delayed: &[myriad::EXILE],
    ..oracle::ELTUREL_SURVIVORS
};
