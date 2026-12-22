use cantrip_api::*;
use cantrip_mechanics::{delayed, library, select, targets};
use cantrip_oracle as oracle;

/// "Search target opponent's library for a card and exile it. Then that player shuffles. Until the beginning of your next upkeep,
/// you may play that card" (CR 701.23, 701.13, 701.24, 611.2a, 603.7): the card is any card, a land included, and it is the
/// target opponent's library that is searched, the controller being the one who may play what comes out.
/// The delayed ability `graveyard_unplayed` is set up for the card exiled, to act at the next upkeep (CR 603.7).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let found = library::search(g, you, opponent, item.object, SearchDestination::Exile, select::CARD)?;
    let exiled = g.exile_all(&found);
    g.shuffle(opponent);
    if !exiled.is_empty() {
        for &card in &exiled {
            g.allow_play(card, you, PlayGrant { lands: true, expiry: Expiry::UntilYourNextStep(Step::Upkeep), ..PlayGrant::CAST });
        }
        delayed::at_step_on_your_next_turn_about(g, item, Step::Upkeep, 0, &exiled);
    }
    Ok(())
}

/// "At the beginning of your next upkeep, if you haven't played it, put it into its owner's graveyard" (CR 603.7, 400.3, 400.7): a
/// card played since has left exile and is a new object, so only the cards still in exile among those exiled go to their owners'
/// graveyards.
fn graveyard_unplayed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let unplayed = library::still_exiled(g, g.event_objects(item));
    g.put_into_graveyard(&unplayed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}").and(TAP).and(SACRIFICE_THIS), search, "{2}, {T}, Sacrifice this artifact: Search target opponent's library for a card and exile it. Then that player shuffles. Until the beginning of your next upkeep, you may play that card. At the beginning of your next upkeep, if you haven't played it, put it into its owner's graveyard.").targets(&[targets::OPPONENT])],
    delayed: &[delayed_trigger(graveyard_unplayed, "At the beginning of your next upkeep, if you haven't played it, put it into its owner's graveyard.")],
    ..oracle::GRINNING_TOTEM
};
