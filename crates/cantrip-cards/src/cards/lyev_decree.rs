use cantrip_api::*;
use cantrip_mechanics::{detain, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS.between(0, 2)], detain::detain_targets), ..oracle::LYEV_DECREE };
