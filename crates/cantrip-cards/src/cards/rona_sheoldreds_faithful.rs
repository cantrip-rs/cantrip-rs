use cantrip_api::*;
use cantrip_mechanics::triggers::INSTANT_OR_SORCERY_YOU_CAST;
use cantrip_mechanics::{cast_from_your_graveyard, effects};
use cantrip_oracle as oracle;

// "Whenever you cast an instant or sorcery spell, each opponent loses 1 life." (CR 603.2): the trigger watches only
// spells you cast, and a copy is not cast; the loss is the shared one-life effect.
//
// "You may cast this card from your graveyard by discarding two cards in addition to paying its other costs." (CR
// 113.6e-f, 601.3, 118.8): cast for its mana cost or an alternative cost it has, with two cards discarded on top.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        effects::each_opponent_loses_1_life,
        "Whenever you cast an instant or sorcery spell, each opponent loses 1 life.",
    )],
    exile_casts: &[ExileCast {
        text: "Cast from your graveyard by discarding two cards",
        additional: discard_cards(2),
        ..cast_from_your_graveyard::PERMISSION
    }],
    ..oracle::RONA_SHEOLDREDS_FAITHFUL
};
