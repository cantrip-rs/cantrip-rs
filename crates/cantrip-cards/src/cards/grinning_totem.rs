use cantrip_api::*;
use cantrip_mechanics::{history, library, select, targets};
use cantrip_oracle as oracle;

/// "Search target opponent's library for a card and exile it. Then that player shuffles. Until the beginning of your next upkeep,
/// you may play that card" (CR 701.23, 701.13, 701.24, 611.2a, 603.7): the card is any card, a land included, and it is the
/// target opponent's library that is searched, the controller being the one who may play what comes out.
/// The delayed ability `graveyard_unplayed` is set up for the card exiled, to trigger at the next upkeep of yours to begin (CR 603.7):
/// this turn's too, where an effect gives you another one (Obeka, Splitter of Seconds).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let found = library::search(g, you, opponent, item.object, SearchDestination::Exile, select::CARD)?;
    let exiled = g.exile_all(&found);
    g.shuffle(opponent);
    if let Some(&card) = exiled.first() {
        g.allow_play(card, you, PlayGrant { lands: true, expiry: Expiry::UntilYourNextStep(Step::Upkeep), ..PlayGrant::CAST });
        g.delayed_trigger(
            DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(you) },
            item.object,
            you,
            AbilityRef::delayed(item.ability.card, 0),
            Target::Object(card),
        );
    }
    Ok(())
}

/// "If you haven't played it" (CR 603.4): asked of the card exiled as the upkeep begins and again as the ability resolves. A card
/// that left exile some other way hasn't been played.
fn you_havent_played_it(q: &dyn Query, asker: &Asker) -> bool {
    let how = EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0);
    q.event_subject().object().is_some_and(|card| !history::played_card(q, card, asker.controller, how))
}

/// "Put it into its owner's graveyard" (CR 603.7c, 400.3, 400.7): if it is still the card exiled.
fn graveyard_unplayed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let unplayed = library::still_exiled(g, item.subject.object().as_slice());
    g.put_into_graveyard(&unplayed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}").and(TAP).and(SACRIFICE_THIS), search, "{2}, {T}, Sacrifice this artifact: Search target opponent's library for a card and exile it. Then that player shuffles. Until the beginning of your next upkeep, you may play that card. At the beginning of your next upkeep, if you haven't played it, put it into its owner's graveyard.").targets(&[targets::OPPONENT])],
    delayed: &[delayed_trigger(graveyard_unplayed, "At the beginning of your next upkeep, if you haven't played it, put it into its owner's graveyard.").condition(you_havent_played_it)],
    ..oracle::GRINNING_TOTEM
};
