use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice any number of artifacts. When you sacrifice one or more artifacts this way, ..." (CR 701.21a, 603.12): chosen as the
/// ability resolves and sacrificed together; the reflexive ability counts the ones really sacrificed, and none is none.
fn sonic_booster(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let sacrificed = effects::may_sacrifice(g, you, item.object, select::artifact_cards(select::ANY_NUMBER))?;
    if !sacrificed.is_empty() {
        let card = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(card, 0), Target::None, sacrificed.count());
    }
    Ok(())
}

/// "Tap up to that many target creatures and draw that many cards": the cards are as many as the artifacts, however many targets
/// were chosen.
fn tap_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets(g, item)?;
    g.draw(item.controller, item.x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        sonic_booster,
        "Sonic Booster \u{2014} Whenever Nyssa of Traken attacks, sacrifice any number of artifacts. When you sacrifice one or more artifacts this way, tap up to that many target creatures and draw that many cards.",
    )],
    delayed: &[delayed_trigger(tap_and_draw, "When you sacrifice one or more artifacts this way, tap up to that many target creatures and draw that many cards.")
        .targets(&[targets::CREATURE.between(0, TargetSpec::COUNTED)])],
    play_rules: &[PlayRule::MaximumHandSize(None)],
    ..oracle::NYSSA_OF_TRAKEN
};
