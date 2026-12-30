use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever Loran or another legendary creature you control enters" (CR 201.5, 603.6a): Loran's own entering counts even if it is
/// no legendary creature then.
fn this_or_another_legendary_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| triggers::legendary_creature_you_control_enters(q, me, event))
}

/// "Whenever Loran or another legendary creature you control enters, return target artifact card from your graveyard to your hand"
/// (CR 603.6a, 115.1): one trigger for one creature that enters, and the target is an artifact card in your graveyard only.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_legendary_creature_you_control_enters),
        effects::return_first_target_to_hand,
        "Whenever Loran or another legendary creature you control enters, return target artifact card from your graveyard to your hand.",
    )
    .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::LORAN_DISCIPLE_OF_HISTORY
};
