use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Any player may cast creature spells with mana value 3 or less" (CR 118.9, 601.2b): any player, judged on the face being
/// cast, by its mana value, whatever is paid for it.
fn creature_spells_of_mana_value_3_or_less(q: &dyn Query, _: &Asker, spell: ObjectId, _: PlayerId) -> bool {
    q.chars(spell).is(CardType::Creature) && q.mana_value(spell) <= 3
}

pub static CARD: CardDef = CardDef {
    spell_alternatives: &[SpellAlternative {
        text: "Without paying its mana cost",
        applies: creature_spells_of_mana_value_3_or_less,
        cost: InsteadOfManaCost::WithoutPaying,
        // "... and as though they had flash": only a cast for this cost (the ruling).
        flash: true,
        ..SpellAlternative::PLAIN
    }],
    ..oracle::ALUREN
};
