use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::put_first_target_on_top_of_library,
        "When this creature enters, put up to one target instant or sorcery card from your graveyard on top of your library.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD.optional()])],
    ..oracle::BIBLIOPLEX_ASSISTANT
};
