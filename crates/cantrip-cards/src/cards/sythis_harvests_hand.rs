use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ENCHANTMENT_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast an enchantment spell, you gain 1 life and draw a card." A cast trigger (CR 601.2i, 603.2): it
/// triggers on the spell's types as it is on the stack and resolves before that spell; the life first, then the card,
/// as the sentence reads (CR 119.3, 121.1). Sythis is not on the battlefield while it is itself a spell, so its own
/// cast does not trigger it (ruling 2021-06-18).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ENCHANTMENT_SPELL_YOU_CAST,
        effects::gain_life_then_draw::<1, 1>,
        "Whenever you cast an enchantment spell, you gain 1 life and draw a card.",
    )],
    ..oracle::SYTHIS_HARVESTS_HAND
};
