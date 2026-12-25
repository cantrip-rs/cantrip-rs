use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another black creature you control enters" (CR 603.6a, 105.2): a creature other than the source, under your control
/// as it enters, that is black as it enters (the layers give its colour). Only this card needs the colour test, so it stays here.
fn another_black_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::another_creature_you_control_enters(q, me, event)?;
    let Event::ZoneChange { new, .. } = event else { return None };
    let black = q.words(me.source).color(Color::Black);
    if q.chars(*new).colors.has(black) { Fired::PLAIN } else { None }
}

/// "Whenever another black creature you control enters, target creature gains intimidate until end of turn." (CR 603.1, 611.2a,
/// 702.13.) The target is chosen as the trigger goes on the stack and must still be a creature as it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_black_creature_you_control_enters),
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Intimidate]).0 }>,
        "Whenever another black creature you control enters, target creature gains intimidate until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SHADOW_ALLEY_DENIZEN
};
