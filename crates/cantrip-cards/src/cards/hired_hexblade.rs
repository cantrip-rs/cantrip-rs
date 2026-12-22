use cantrip_api::*;
use cantrip_mechanics::{effects, history, spent, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "If mana from a Treasure was spent to cast it" (CR 603.4, 601.2h): asked of the spell this permanent was (`history::cast_of`).
/// Nothing was spent on one that was not cast. `mana_told_apart` keeps a Treasure's mana apart from other mana of its colour in the
/// pool, so its controller chooses which of the two pays.
fn mana_from_a_treasure_was_spent_to_cast(q: &dyn Query, asker: &Asker) -> bool {
    history::cast_of(q, asker.source).is_some_and(|cast| spent::mana_from_a_treasure_spent_to_cast(q, cast.spell))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::draw_a_card_and_lose_1_life,
        "When this creature enters, if mana from a Treasure was spent to cast it, you draw a card and you lose 1 life.",
    )
    .condition(mana_from_a_treasure_was_spent_to_cast)],
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::HIRED_HEXBLADE
};
