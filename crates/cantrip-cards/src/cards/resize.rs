use cantrip_api::*;
use cantrip_mechanics::{effects, recover, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<3, 3>),
    abilities: &[recover::ability(
        |g, item| recover::pay_or_exile(g, item, cost("{1}{G}")),
        "Recover {1}{G} (When a creature is put into your graveyard from the battlefield, you may pay {1}{G}. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)",
    )],
    ..oracle::RESIZE
};
