use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If you played a land this turn, add {B} instead": asked of the turn's history, on any player's turn. `Player::lands_played` is reset only as
/// its player's own turn begins, so on an opponent's it still tells of the turn before. A land put onto the battlefield is not played (CR
/// 305.4).
fn add_black_if_a_land_was_played(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let played = g.history().select(EventQuery::kind(EventMask::LAND_PLAYED).this_turn().player(asker.controller)).next().is_some();
    let mana = if played { Mana::B } else { Mana::U };
    g.add_mana(asker.controller, mana, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_by(add_black_if_a_land_was_played), "{T}: Add {U}. If you played a land this turn, add {B} instead.")],
    ..oracle::RIVER_OF_TEARS
};
