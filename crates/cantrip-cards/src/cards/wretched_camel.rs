use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, subtype_cards_in_graveyard, targets, triggers};
use cantrip_oracle as oracle;

const DESERT: u16 = lands::sub(Subtype::Desert);

/// "if you control a Desert or there is a Desert card in your graveyard" (CR 603.4): one condition, true as this creature dies and
/// again as the ability resolves, though not necessarily by the same Desert or the same half (the 2017-07-14 ruling).
fn a_desert_of_yours(q: &dyn Query, asker: &Asker) -> bool {
    statics::you_control_a::<DESERT>(q, asker)
        || subtype_cards_in_graveyard(q, asker.controller, lands::word(q, asker.source, DESERT)) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::target_player_discards::<1>,
        "When this creature dies, if you control a Desert or there is a Desert card in your graveyard, target player discards a card.",
    )
    .condition(a_desert_of_yours)
    .targets(&[targets::PLAYER])],
    ..oracle::WRETCHED_CAMEL
};
