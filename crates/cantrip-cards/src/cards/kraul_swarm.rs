use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(discard(1, targets::filters::creature)),
        effects::return_this_to_hand,
        "{2}{B}, Discard a creature card: Return this card from your graveyard to your hand.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::KRAUL_SWARM
};
