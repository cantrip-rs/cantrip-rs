use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[cumulative_upkeep!(
            Payment::Mana(mana("{2}")),
            "Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        )],
    untap_bans: &[|q, _, permanent| q.chars(permanent).supertypes.snow],
    ..oracle::FREYALISES_RADIANCE
};
