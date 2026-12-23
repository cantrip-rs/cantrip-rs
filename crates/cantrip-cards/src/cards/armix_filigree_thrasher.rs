use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever Armix attacks, you may discard a card. When you do, ..." (CR 701.9, 603.12): the optional discard happens on
/// resolution; only then is the reflexive ability created. Its subject is Armix, the attacking creature, so "defending player
/// controls" reads the defender of that attack (CR 506.2, 508.5).
fn discard_for_minus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_a_card(g, item)? {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::Object(item.object));
    }
    Ok(())
}

/// "Target creature defending player controls gets -X/-X until end of turn, where X is the number of artifacts you control plus
/// the number of artifact cards in your graveyard" (CR 608.2h): X is counted as the reflexive ability resolves, the discarded
/// card already in the graveyard.
fn target_gets_minus_x_minus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let in_graveyard = g.state().graveyard_cards(item.controller).filter(|&card| g.chars(card).is(CardType::Artifact)).count();
    let x = (artifacts_you_control(g, item.controller) + in_graveyard) as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        discard_for_minus_x,
        "Whenever Armix attacks, you may discard a card. When you do, target creature defending player controls gets -X/-X until end of turn, where X is the number of artifacts you control plus the number of artifact cards in your graveyard.",
    )],
    delayed: &[delayed_trigger(
        target_gets_minus_x_minus_x,
        "When you do, target creature defending player controls gets -X/-X until end of turn, where X is the number of artifacts you control plus the number of artifact cards in your graveyard.",
    )
    .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS])],
    ..oracle::ARMIX_FILIGREE_THRASHER
};
