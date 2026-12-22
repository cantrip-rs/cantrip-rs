use cantrip_api::*;
use cantrip_mechanics::{effects, recover, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_LAND], effects::destroy_first_target),
    abilities: &[recover::ability(
        |g, item| recover::pay_or_exile(g, item, cost("{R}{R}")),
        "Recover {R}{R} (When a creature is put into your graveyard from the battlefield, you may pay {R}{R}. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)",
    )],
    ..oracle::ICEFALL
};
