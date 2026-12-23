use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This enchantment becomes a 3/4 Gargoyle creature with flying and protection from red" (CR 205.1a, 611.2a): for good, and an
/// enchantment no longer. The color is a word of this card's own text (CR 612.2).
fn become_a_gargoyle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let red = ColorSet::of(g.words(item.object).color(Color::Red));
    effects::this_becomes_only_a_creature(g, item, Subtype::Gargoyle, (3, 4), Keywords::of(&[Keyword::Flying]), red);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::opponent_casts_creature_spell),
        become_a_gargoyle,
        "When an opponent casts a creature spell, if this permanent is an enchantment, this enchantment becomes a 3/4 Gargoyle creature with flying and protection from red.",
    )
    .condition(effects::this_is_an_enchantment)],
    ..oracle::OPAL_GUARDIAN
};
