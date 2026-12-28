use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target permanent you control gains protection from white until end of turn" (CR 702.16a, 611.2a): the color its text says now (CR 612.2).
fn target_gains_protection_from_white(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let white = g.words(item.object).color(Color::White);
    g.add_effect(item.object, permanent, EffectKind::Protection(ColorSet::of(white)), Duration::EndOfTurn);
    Ok(())
}

/// "Target spell or permanent becomes white until end of turn" (CR 105.3, 611.2a): the colour is replaced, and it reverts
/// at the cleanup step of this turn, so a permanent spell that becomes white enters white (2016 ruling).
fn target_becomes_white_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = targets::object(g, item, 0) else { return Ok(()) };
    let colors = g.words(item.object).colors(ColorSet::of(Color::White));
    g.add_effect(item.object, object, EffectKind::SetColors(colors), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{W}"),
            target_gains_protection_from_white,
            "{1}{W}: Target permanent you control gains protection from white until end of turn.",
        )
        .targets(&[targets::PERMANENT_YOU_CONTROL]),
        ability(
            cost("{1}"),
            target_becomes_white_until_end_of_turn,
            "{1}: Target spell or permanent becomes white until end of turn.",
        )
        .targets(&[targets::SPELL_OR_PERMANENT]),
    ],
    ..oracle::EIGHT_AND_A_HALF_TAILS
};
