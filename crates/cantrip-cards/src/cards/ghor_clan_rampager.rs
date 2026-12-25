use cantrip_api::*;
use cantrip_mechanics::{bloodrush, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bloodrush::ability(
        mana("{R}{G}"),
        effects::target_creature_gets_and_gains_trample::<4, 4>,
        "Bloodrush \u{2014} {R}{G}, Discard this card: Target attacking creature gets +4/+4 and gains trample until end of turn.",
    )],
    ..oracle::GHOR_CLAN_RAMPAGER
};
