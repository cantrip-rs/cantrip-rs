use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<3>),
    abilities: &[
        triggers::cycling(mana("{5}{B}{R}{G}"), "Cycling {5}{B}{R}{G} ({5}{B}{R}{G}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, effects::damage_first_target::<6>, "When you cycle this card, it deals 6 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::RESOUNDING_THUNDER
};
