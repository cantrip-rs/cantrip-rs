use cantrip_api::*;
use cantrip_mechanics::{effects, recover, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand),
    abilities: &[recover::ability(
        |g, item| recover::pay_or_exile(g, item, cost("{2}{B}")),
        "Recover {2}{B} (When a creature is put into your graveyard from the battlefield, you may pay {2}{B}. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)",
    )],
    ..oracle::GRIM_HARVEST
};
