use cantrip_api::*;
use cantrip_mechanics::tokens::{self, RED_GREEN_GOBLIN_WARRIOR};
use cantrip_mechanics::{conspire, statics, triggers};
use cantrip_oracle as oracle;

/// "Create two 1/1 red and green Goblin Warrior creature tokens" (CR 111.1, 111.4), both at once.
fn two_goblin_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &RED_GREEN_GOBLIN_WARRIOR, 2)?;
    Ok(())
}

/// "Each red or green instant or sorcery spell you cast" (CR 601.2i, 105.2, 707.10), judged as it is on the stack, the color words
/// read through the words of Wort's text (CR 612).
fn red_or_green_instant_or_sorcery_you_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    let words = view.words(source);
    (chars.colors.has(words.color(Color::Red)) || chars.colors.has(words.color(Color::Green)))
        && statics::instant_or_sorcery_spell_you_cast(view, source, affected, chars)
}

pub static EXTRA: &[&CardDef] = &[&RED_GREEN_GOBLIN_WARRIOR];

pub static CARD: CardDef = CardDef {
    labels: &["Cast without conspire", "Conspire: tap two untapped creatures you control that share a color with it"],
    abilities: &[triggered(triggers::THIS_ENTERS, two_goblin_warriors, "When Wort enters, create two 1/1 red and green Goblin Warrior creature tokens.")],
    delayed: &[conspire::trigger("Conspire (As you cast the spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose new targets for the copy.)")],
    statics: &[static_ability(
        Layer::Ability,
        red_or_green_instant_or_sorcery_you_cast,
        statics::grant_delayed_ability,
        "Each red or green instant or sorcery spell you cast has conspire.",
    )
    .everywhere()],
    ..oracle::WORT_THE_RAIDMOTHER
};
