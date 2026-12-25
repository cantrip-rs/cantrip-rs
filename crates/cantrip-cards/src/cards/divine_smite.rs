use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature or planeswalker an opponent controls phases out. If that permanent is black, exile it instead." (CR 608.2c,
/// 702.26b, 701.13): one or the other, by its colors as the spell resolves; the color word is read through this spell's words
/// (CR 612.2).
fn smite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    if g.chars(permanent).colors.has(g.words(item.object).color(Color::Black)) {
        g.exile(permanent);
    } else {
        g.phase_out(&[permanent]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS], smite),
    ..oracle::DIVINE_SMITE
};
