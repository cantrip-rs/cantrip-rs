use cantrip_api::*;
use cantrip_mechanics::{effects, recover, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_POWER_2_OR_LESS], effects::destroy_first_target),
    abilities: &[recover::ability(
        |g, item| recover::pay_or_exile(g, item, cost("{1}{B}{B}")),
        "Recover {1}{B}{B} (When a creature is put into your graveyard from the battlefield, you may pay {1}{B}{B}. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)",
    )],
    ..oracle::KROVIKAN_ROT
};
