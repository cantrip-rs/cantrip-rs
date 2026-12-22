use cantrip_api::*;
use cantrip_mechanics::{effects, recover};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::gain_life_amount::<4>),
    abilities: &[recover::ability(
        |g, item| recover::pay_or_exile(g, item, cost("{1}{W}")),
        "Recover {1}{W} (When a creature is put into your graveyard from the battlefield, you may pay {1}{W}. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)",
    )],
    ..oracle::SUNS_BOUNTY
};
