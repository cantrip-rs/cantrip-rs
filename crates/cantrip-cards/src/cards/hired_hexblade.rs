use cantrip_api::*;
use cantrip_mechanics::{effects, spent, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// `mana_told_apart` keeps a Treasure's mana apart from other mana of its colour in the pool, so the controller of Hired Hexblade
/// chooses which of the two pays (CR 601.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::draw_a_card_and_lose_1_life,
        "When this creature enters, if mana from a Treasure was spent to cast it, you draw a card and you lose 1 life.",
    )
    .condition(spent::mana_from_a_treasure_spent_to_cast_this)],
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::HIRED_HEXBLADE
};
