use cantrip_api::*;
use cantrip_mechanics::{statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Choose target opponent. That player puts this card from its owner's graveyard onto the battlefield under their control at
/// the beginning of the next end step." (CR 603.7a, 400.7e): a delayed triggered ability of the creature's controller, about the
/// card the creature became, or each card a merged permanent became (CR 731.3c). A token becomes no card to put.
fn choose_target_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let cards = g.found_all_after_move(item.object);
    if !cards.is_empty() {
        g.delayed_trigger_with(
            DelayedWhen::Step { step: Step::End, on_turn_of: None },
            item.object,
            item.controller,
            AbilityRef::delayed(item.ability.card, 1),
            Target::Player(opponent),
            &cards,
        );
    }
    Ok(())
}

/// "That player puts this card from its owner's graveyard onto the battlefield under their control" (CR 603.7c, 400.7): only what
/// was put there, if it is still in that graveyard.
fn that_player_puts_it_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let cards: Vec<(ObjectId, PlayerId, bool, PlayerId)> = g
        .event_objects(item)
        .iter()
        .filter(|&&card| is_live(g, card) && g.obj(card).zone.is(ZoneKind::Graveyard))
        .map(|&card| (card, player, false, player))
        .collect();
    g.put_all_onto_battlefield_by(&cards, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures,
        statics::grant_delayed_ability,
        "Each creature has \"When this creature dies, choose target opponent. That player puts this card from its owner's graveyard onto the battlefield under their control at the beginning of the next end step.\"",
    )],
    delayed: &[
        triggered(
            triggers::THIS_DIES,
            choose_target_opponent,
            "When this creature dies, choose target opponent. That player puts this card from its owner's graveyard onto the battlefield under their control at the beginning of the next end step.",
        )
        .targets(&[targets::OPPONENT]),
        delayed_trigger(that_player_puts_it_onto_the_battlefield, "That player puts this card from its owner's graveyard onto the battlefield under their control at the beginning of the next end step."),
    ],
    ..oracle::ENDLESS_WHISPERS
};
