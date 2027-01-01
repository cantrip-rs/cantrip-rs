use cantrip_api::*;
use cantrip_mechanics::{effects, pump, triggers};
use cantrip_oracle as oracle;

/// "If you control a legendary Assassin" (CR 603.4): any permanent you control that is legendary and an Assassin, the type read
/// through the Spy's words (CR 612.2).
fn you_control_a_legendary_assassin(q: &dyn Query, asker: &Asker) -> bool {
    let assassin = q.words(asker.source).subtype(Subtype::Assassin);
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let chars = q.chars(id);
        chars.supertypes.legendary && chars.has_subtype(assassin)
    })
}

/// "This creature gets +1/+0 until end of turn and can't be blocked this turn" (CR 611.2a, 509.1b).
fn pump_and_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        pump(g, item.object, item.object, 1, 0);
        effects::this_cant_be_blocked_this_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        pump_and_cant_be_blocked,
        "At the beginning of combat on your turn, if you control a legendary Assassin, this creature gets +1/+0 until end of turn and can't be blocked this turn.",
    )
    .condition(you_control_a_legendary_assassin)],
    ..oracle::BROTHERHOOD_SPY
};
