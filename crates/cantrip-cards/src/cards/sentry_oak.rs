use cantrip_api::*;
use cantrip_mechanics::{clash, effects, pump, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

const MAY_CLASH: Question = Question::new("ClashForSentryOak", "clash with an opponent?", "", "Clash", "Don't").no_default();

/// "At the beginning of combat on your turn, you may clash with an opponent. If you win, this creature gets +2/+0 and loses defender until
/// end of turn" (CR 701.30, 611.2a, 702.3): the pump and the loss of defender are one instruction, on this creature as it resolves (CR 400.7).
fn may_clash_then_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_CLASH))? {
        return Ok(());
    }
    if clash::with_an_opponent(g, item)?.won {
        instruction(g, |g| {
            pump(g, item.object, item.object, 2, 0);
            g.add_effect(item.object, item.object, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Defender])), Duration::EndOfTurn);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        may_clash_then_attack,
        "At the beginning of combat on your turn, you may clash with an opponent. If you win, this creature gets +2/+0 and loses defender until end of turn.",
    )],
    ..oracle::SENTRY_OAK
};
