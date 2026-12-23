use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Choose a nonland card name, then target player reveals their hand and discards all cards with that name" (CR 201.4, 701.20a, 701.9a):
/// the name is chosen as this resolves, before the hand is seen, and is asked for even when the hand is empty.
fn name_then_discard_all_with_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let Some(name) = effects::name_a_card(g, item, NameKind::NONLAND, None)? else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.reveal(player, &hand);
    let named: Vec<_> = hand.into_iter().filter(|&id| library::object_has_name(g, id, name)).collect();
    g.discard_revealed(&named);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_FIRST_MAIN_PHASE,
        effects::may_sacrifice_a_creature_when_you_do,
        "At the beginning of your first main phase, you may sacrifice a creature. When you do, choose a nonland card name, then target player reveals their hand and discards all cards with that name.",
    )],
    delayed: &[delayed_trigger(
        name_then_discard_all_with_it,
        "When you do, choose a nonland card name, then target player reveals their hand and discards all cards with that name.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::CABAL_THERAPIST
};
