use cantrip_api::*;
use cantrip_mechanics::triggers::you_cast_a_spell_with_mana_value_at_least;
use cantrip_mechanics::{delayed, effects};
use cantrip_oracle as oracle;

/// I: "This Saga deals 4 damage to each non-Giant creature and each planeswalker." (CR 120.3): all the damage is dealt together,
/// each creature that is not a Giant and each planeswalker, a planeswalker that is also a Giant creature included, once each. The
/// word "Giant" is read through this Saga's text (CR 612.2).
fn damage_each_non_giant_creature_and_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let giant = g.words(item.object).subtype(Subtype::Giant);
    effects::damage_each_creature_and_planeswalker_where(g, item, 4, |q, id| {
        let chars = q.chars(id);
        chars.is(CardType::Planeswalker) || !chars.has_subtype(giant)
    });
    Ok(())
}

/// II: "Scry 3." (CR 701.22): the controller looks at the top three cards and orders them as they choose.
fn scry_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 3)
}

/// The delayed ability (CR 603.7b), made by chapter III: "whenever you cast a spell with mana value 5 or
/// greater this turn, draw two cards, then discard a card" (CR 121.1, 701.9). The mana value is the spell's own (CR 202.3e).
const WHEN_YOU_CAST_BIG_SPELL: &str = "Whenever you cast a spell with mana value 5 or greater this turn, draw two cards, then discard a card.";

/// III: sets up the delayed ability, which lasts for the rest of this turn (CR 603.7b).
fn whenever_you_cast_a_big_spell_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, damage_each_non_giant_creature_and_planeswalker, "I \u{2014} This Saga deals 4 damage to each non-Giant creature and each planeswalker."),
        chapter(2, scry_three, "II \u{2014} Scry 3."),
        chapter(3, whenever_you_cast_a_big_spell_this_turn, "III \u{2014} Whenever you cast a spell with mana value 5 or greater this turn, draw two cards, then discard a card."),
    ],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_with_mana_value_at_least::<5>),
        effects::draw_then_discard::<2, 1>,
        WHEN_YOU_CAST_BIG_SPELL,
    )],
    ..oracle::BATTLE_OF_FROST_AND_FIRE
};
