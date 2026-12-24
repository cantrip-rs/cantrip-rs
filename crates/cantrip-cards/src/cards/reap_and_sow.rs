use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, library, targets};
use cantrip_oracle as oracle;

/// The land searched for may be any land card, and it enters untapped (CR 701.23a).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::destroy_first_target, "Destroy target land.").targets(&[targets::LAND]),
    mode(library::search_for_a_land_onto_the_battlefield, "Search your library for a land card, put that card onto the battlefield, then shuffle."),
]);

/// "Entwine {1}{G}" (CR 702.42a). Entwined with its only target gone, the spell doesn't resolve, and nothing is searched for (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{1}{G}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {1}{G} (choose both)"],
    ..oracle::REAP_AND_SOW
};
