use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever you cycle a card" (CR 702.29c): any card you cycle, whichever zone it was cycled from, is the event; the trigger is
/// about the creature that has it, so it does not look at the card.
fn you_cycle_a_card(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Cycled { player, .. } = *event else { return None };
    if player == me.controller { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::CYCLED, you_cycle_a_card),
        effects::tap_targets,
        "Whenever you cycle a card, tap target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::SNARE_TACTICIAN
};
