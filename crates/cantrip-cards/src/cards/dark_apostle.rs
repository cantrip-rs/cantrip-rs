use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

fn noncreature_spell(q: &dyn Query, _: &Asker, spell: ObjectId, _: PlayerId) -> bool {
    !q.chars(spell).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}, {T}"),
        effects::your_spells_gain_this_turn,
        "Gift of Chaos \u{2014} {3}, {T}: The next noncreature spell you cast this turn has cascade. (When you cast that spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)",
    )],
    delayed: &[triggers::CASCADE],
    lasting_spell_gains: &[LastingSpellGain {
        text: "The next noncreature spell you cast this turn has cascade.",
        gain: SpellGain { gains: noncreature_spell, ability: 0 },
        next: true,
    }],
    ..oracle::DARK_APOSTLE
};
