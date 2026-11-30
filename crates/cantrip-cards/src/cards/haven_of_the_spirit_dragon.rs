use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Dragon creature card or Ugin planeswalker card from your graveyard" (CR 115.1, 205.3, 400.7): a creature card with the
/// Dragon type or a planeswalker card with the Ugin type, in your graveyard. "Dragon" and "Ugin" are words of this card's text
/// (CR 612.2).
fn dragon_creature_or_ugin_planeswalker_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    let words = q.words(asker.source);
    let chars = q.chars(id);
    let dragon_creature = targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature]) && chars.has_subtype(words.subtype(Subtype::Dragon));
    let ugin_planeswalker = targets::card_in_your_graveyard(q, asker, t, &[CardType::Planeswalker]) && chars.has_subtype(words.subtype(Subtype::Ugin));
    dragon_creature || ugin_planeswalker
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            TAP,
            add_any_color(1).only_for(ManaRestriction::Subtypes(SubtypeSpells { creature: true, ..SubtypeSpells::of(Subtype::Dragon) })),
            "{T}: Add one mana of any color. Spend this mana only to cast a Dragon creature spell.",
        ),
        ability(
            cost("{2}").and(TAP).and(SACRIFICE_THIS),
            effects::return_first_target_to_hand,
            "{2}, {T}, Sacrifice this land: Return target Dragon creature card or Ugin planeswalker card from your graveyard to your hand.",
        )
        .targets(&[target(dragon_creature_or_ugin_planeswalker_card_in_your_graveyard)]),
    ],
    ..oracle::HAVEN_OF_THE_SPIRIT_DRAGON
};
