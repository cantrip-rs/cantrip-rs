use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an enchantment is put into a graveyard from the battlefield, draw a card." (CR 603.10a, 700.4): any enchantment, a
/// token too, whoever controlled it, this creature included if it is one at the time (`of_types_dies` looks back at it as it
/// was on the battlefield). The controller of the enchantment is not asked about; the draw is for this creature's controller.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, triggers::of_types_dies::<{ triggers::types::ENCHANTMENT }>),
        effects::draw_a_card,
        "Whenever an enchantment is put into a graveyard from the battlefield, draw a card.",
    )],
    ..oracle::FEMEREF_ENCHANTRESS
};
