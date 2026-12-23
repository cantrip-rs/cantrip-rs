use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{itself, minus_one_minus_one_per_card_in_your_hand};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        minus_one_minus_one_per_card_in_your_hand,
        "This creature gets -1/-1 for each card in your hand.",
    )],
    abilities: &[ability(
        cost("{3}{U}").and(discard_cards(3)),
        effects::return_this_card_to_battlefield_tapped,
        "{3}{U}, Discard three cards: Return this card from your graveyard to the battlefield tapped.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::GERALFS_MASTERPIECE
};
