use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a Spirit or Arcane spell, you may draw a card." (CR 603.2, 121.1, 121.2b): the controller is asked as the trigger
/// resolves, and the card is drawn on a yes.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
        effects::may_draw_a_card,
        "Whenever you cast a Spirit or Arcane spell, you may draw a card.",
    )],
    ..oracle::SIRE_OF_THE_STORM
};
