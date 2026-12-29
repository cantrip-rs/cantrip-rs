use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_ATTACK,
            |g, item| {
                effects::pump_other_creatures_you_control_and_gain(g, item, 2, 2, &[Keyword::Indestructible]);
                Ok(())
            },
            "Whenever you attack, other creatures you control get +2/+2 and gain indestructible until end of turn.",
        ),
        unearth::ability_for(
            Cost::pay_energy(8),
            "Unearth\u{2014}Pay eight {E}. (Pay eight energy counters: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)",
        ),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::SALVATION_COLOSSUS
};
