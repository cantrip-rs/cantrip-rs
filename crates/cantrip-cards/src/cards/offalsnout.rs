use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_LEAVES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{B}")), "Evoke {B}")],
    abilities: &[
        evoke::sacrifice_trigger("When Offalsnout enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_LEAVES, effects::exile_first_target, "When this creature leaves the battlefield, exile target card from a graveyard.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::OFFALSNOUT
};
