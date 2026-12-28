use cantrip_api::*;
use cantrip_mechanics::{choose, effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may cast a permanent spell from your hand with mana value equal to 1 plus the greatest
/// mana value among other permanents you control without paying its mana cost. If you don't, scry 1." The spell is cast as the
/// trigger resolves or not at all (CR 608.2g, 118.9); a permanent spell is any spell that isn't an instant or a sorcery, its
/// mana value that of the spell as cast (CR 601.3e, 709.3b, 107.3b). The enchantment itself is not one of the "other" permanents.
fn cast_or_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let source = item.object;
    let cast = choose::may_cast_from_hand_free_spell(g, you, source, "permanent spell", |g, card, w| {
        let greatest = g.permanents_of(you).into_iter().filter(|&id| id != source).map(|id| g.mana_value(id)).max().unwrap_or(0);
        let spell = g.chars_as_cast(card, w.way, you);
        !(spell.is(CardType::Instant) || spell.is(CardType::Sorcery)) && w.mana_value == greatest + 1
    })?;
    if cast.is_none() {
        effects::scry_one(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        cast_or_scry,
        "At the beginning of your upkeep, you may cast a permanent spell from your hand with mana value equal to 1 plus the greatest mana value among other permanents you control without paying its mana cost. If you don't, scry 1.",
    )],
    ..oracle::IN_SEARCH_OF_GREATNESS
};
