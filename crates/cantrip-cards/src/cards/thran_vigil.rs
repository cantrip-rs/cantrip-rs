use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, your_turn};
use cantrip_oracle as oracle;

/// "Whenever one or more artifact and/or creature cards leave your graveyard during your turn" (CR 603.2c, 603.10a): a card of
/// the source's controller's graveyard, as a card there, that is an artifact or a creature, going to any other zone, while the
/// source's controller is the active player (CR 102.1). Whose turn it is belongs to the event, so it is asked here, not again as
/// the ability resolves. The cards that left together are the subjects of the matching events, so the batch triggers it once.
fn artifact_or_creature_cards_leave_your_graveyard_during_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if !your_turn(q, me) {
        return None;
    }
    let fired = triggers::cards_leave_your_graveyard(q, me, event)?;
    let chars = q.chars(fired.subject.object()?);
    (chars.is(CardType::Artifact) || chars.is(CardType::Creature)).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, artifact_or_creature_cards_leave_your_graveyard_during_your_turn),
        effects::plus_one_counter_on_target,
        "Whenever one or more artifact and/or creature cards leave your graveyard during your turn, put a +1/+1 counter on target creature you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])
    .once_per_batch()],
    ..oracle::THRAN_VIGIL
};
