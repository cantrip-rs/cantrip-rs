use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When an opponent casts a creature spell" (`triggers::opponent_casts_creature_spell`), about the spell: "that spell's colors".
fn about_the_creature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, .. } = event else { return None };
    triggers::opponent_casts_creature_spell(q, me, event)?;
    Fired::about(Target::Object(*spell))
}

/// "It becomes a 4/4 Giant creature with protection from each of that spell's colors" (CR 205.1a, 611.2a, 702.16a): the colors
/// the spell has as the ability resolves, or had as it left the stack (CR 608.2h); they are set then and do not change with it. A
/// colorless spell has none.
fn become_a_giant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = item.subject.object().map_or(ColorSet(0), |spell| g.chars(spell).colors);
    effects::this_becomes_only_a_creature(g, item, Subtype::Giant, (4, 4), Keywords::of(&[]), colors);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, about_the_creature_spell),
        become_a_giant,
        "When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 4/4 Giant creature with protection from each of that spell's colors.",
    )
    .condition(effects::this_is_an_enchantment)],
    ..oracle::OPAL_TITAN
};
