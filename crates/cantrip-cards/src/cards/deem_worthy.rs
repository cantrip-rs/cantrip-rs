use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target::<7>),
    abilities: &[
        triggers::cycling(mana("{3}{R}"), "Cycling {3}{R} ({3}{R}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::may_have_this_deal_n_damage_to_target::<2>,
            "When you cycle this card, you may have it deal 2 damage to target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::DEEM_WORTHY
};
