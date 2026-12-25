use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, targets};
use cantrip_oracle as oracle;

/// Each mode is chosen on its own (CR 700.2), each with its own target (CR 601.2c). Entwined, the destroy comes first, then the
/// return (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::destroy_first_target, "Destroy target creature.").targets(&[targets::CREATURE]),
    mode(effects::return_first_target_to_battlefield, "Return target creature card from your graveyard to the battlefield.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
]);

/// "Entwine\u{2014}Sacrifice three lands" (CR 702.42a): the lands are sacrificed as the spell is cast (CR 601.2h).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(Cost::sacrifice(3, targets::filters::land))),
    labels: &["Cast without entwine (choose one)", "Entwine (sacrifice three lands, choose both)"],
    ..oracle::BETRAYAL_OF_FLESH
};
