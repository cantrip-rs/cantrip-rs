use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}").and(SACRIFICE_THIS), effects::damage_first_target::<1>, "{R}, Sacrifice this artifact: It deals 1 damage to target player or planeswalker.")
            .targets(&[targets::PLAYER_OR_PLANESWALKER]),
        triggered(THIS_DIES, |g, item| effects::draw(g, item, 1), "When this artifact is put into a graveyard from the battlefield, draw a card."),
    ],
    ..oracle::IMPLEMENT_OF_COMBUSTION
};
