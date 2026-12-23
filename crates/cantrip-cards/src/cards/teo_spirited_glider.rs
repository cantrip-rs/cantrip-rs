use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Draw a card, then discard a card. When you discard a nonland card this way, put a +1/+1 counter on target creature you
/// control." The card is drawn first, so it may be the one discarded (CR 701.9); the reflexive ability (CR 603.12) triggers
/// only when a nonland card was discarded, and its target is chosen as it goes on the stack.
fn loot_then_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = g.card_id(&CARD);
    effects::loot_then_reflexive(g, item, AbilityRef::delayed(this, 0))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKS, triggers::creature_you_control_with_flying_attacks),
        loot_then_counter,
        "Whenever one or more creatures you control with flying attack, draw a card, then discard a card. When you discard a nonland card this way, put a +1/+1 counter on target creature you control.",
    )
    .once_per_batch()],
    delayed: &[delayed_trigger(effects::plus_one_counter_on_target, "When you discard a nonland card this way, put a +1/+1 counter on target creature you control.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::TEO_SPIRITED_GLIDER
};
