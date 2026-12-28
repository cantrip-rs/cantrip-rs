use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<3>),
    abilities: &[
        triggers::cycling(mana("{1}{R}{R}"), "Cycling {1}{R}{R} ({1}{R}{R}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::may_have_this_deal_n_damage_to_target::<1>,
            "When you cycle this card, you may have it deal 1 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::SOLAR_BLAST
};
