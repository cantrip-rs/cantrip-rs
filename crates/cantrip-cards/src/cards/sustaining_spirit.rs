use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, replacements};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[cumulative_upkeep!(
            Payment::Mana(mana("{1}{W}")),
            "Cumulative upkeep {1}{W} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        )],
    replacements: &[replacements::DAMAGE_CANT_REDUCE_YOUR_LIFE_BELOW_1],
    ..oracle::SUSTAINING_SPIRIT
};
