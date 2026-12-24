use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, goad, targets};
use cantrip_oracle as oracle;

/// "Nonlegendary creature card from your graveyard" (CR 115.1, 205.4): a creature card in your graveyard without the
/// legendary supertype.
fn nonlegendary_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if !q.chars(id).supertypes.legendary)
}

/// "{T}: Target opponent whose turn it is puts target nonlegendary creature card from your graveyard onto the battlefield under
/// their control. It gains haste. Goad it. At the beginning of the next end step, exile it." The opponent is the one who puts it
/// (CR 608.2c), so it enters under their control. The goad is the Bullies' controller's (CR 701.15a), and the exile at the next
/// end step is a delayed ability of the Bullies' controller (CR 603.7). Nothing if either target is no longer legal.
fn put_it_under_their_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let Some(card) = targets::object(g, item, 1) else { return Ok(()) };
    let creature = g.put_onto_battlefield_by(card, opponent, false, opponent)?;
    if g.is_on_battlefield(creature) {
        effects::gain_haste(g, item.object, creature);
        g.end_sentence();
        goad::goad(g, item, creature);
        let me = g.card_id(&CARD);
        g.delayed_trigger(
            DelayedWhen::Step { step: Step::End, on_turn_of: None },
            item.object,
            item.controller,
            AbilityRef::delayed(me, 0),
            Target::Object(creature),
        );
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, put_it_under_their_control, "{T}: Target opponent whose turn it is puts target nonlegendary creature card from your graveyard onto the battlefield under their control. It gains haste. Goad it. At the beginning of the next end step, exile it.")
        .targets(&[targets::OPPONENT_WHOSE_TURN_IT_IS, target(nonlegendary_creature_card_in_your_graveyard)])],
    delayed: &[delayed_trigger(delayed::exile_subject, "At the beginning of the next end step, exile it.")],
    ..oracle::THE_BEAMTOWN_BULLIES
};
