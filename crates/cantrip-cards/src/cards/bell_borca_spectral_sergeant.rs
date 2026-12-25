use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Bell Borca's power is equal to the greatest number noted for it this turn" (CR 604.3, layer 7a): 0 with none noted, as in
/// every zone but the battlefield. The card is looked at in exile (the ruling), so one exiled face down, with no mana cost, counts as 0
/// (CR 406.3a, 202.3a).
fn greatest_noted_this_turn(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.power = Some(q.state().greatest_noted_this_turn(source) as i32);
}

pub static CARD: CardDef = CardDef {
    notes_exiled_mana_values: true,
    statics: &[characteristic_defining(
        Layer::PtDefine,
        greatest_noted_this_turn,
        "Bell Borca's power is equal to the greatest number noted for it this turn.",
    )],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        library::exile_top_card_play_this_turn,
        "At the beginning of your upkeep, exile the top card of your library. You may play that card this turn.",
    )],
    ..oracle::BELL_BORCA_SPECTRAL_SERGEANT
};
