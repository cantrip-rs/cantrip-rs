use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

fn creature_spell(q: &dyn Query, _: &Asker, spell: ObjectId, _: PlayerId) -> bool {
    q.chars(spell).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}, {T}").and(sacrifice(1, targets::filters::creature)),
        effects::your_spells_gain_this_turn,
        "Jolly Gutpipes \u{2014} {2}, {T}, Sacrifice a creature: The next creature spell you cast this turn has cascade. (When you next cast a creature spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)",
    )],
    delayed: &[triggers::CASCADE],
    lasting_spell_gains: &[LastingSpellGain {
        text: "The next creature spell you cast this turn has cascade.",
        gain: SpellGain { gains: creature_spell, ability: 0 },
        next: true,
    }],
    ..oracle::SLOPPITY_BILEPIPER
};
