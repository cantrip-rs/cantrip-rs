use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a Spirit or Arcane spell, this creature gains protection from the color of your choice until end of turn."
/// (CR 603.1, CR 702.16a): the color is chosen as the trigger resolves (CR 608.2d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
        effects::this_creature_gains_protection_from_chosen_color,
        "Whenever you cast a Spirit or Arcane spell, this creature gains protection from the color of your choice until end of turn.",
    )],
    ..oracle::KAMI_OF_THE_PAINTED_ROAD
};
