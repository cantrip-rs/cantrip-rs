use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[way(Cost::sacrifice(3, targets::filters::artifact), ZoneKind::Hand, "Sacrifice three artifacts")],
    abilities: &[ability(
        exile_from_graveyard_of(3, targets::filters::artifact),
        effects::return_this_to_hand,
        "Exile three artifact cards from your graveyard: Return this card from your graveyard to your hand.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::SALVAGE_TITAN
};
