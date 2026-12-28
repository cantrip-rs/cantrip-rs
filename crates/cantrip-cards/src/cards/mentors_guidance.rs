use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// Whether `player` controls a planeswalker or a permanent with one of the creature types the spell's text names: Cleric,
/// Druid, Shaman, Warlock or Wizard (CR 205.2a, 205.3m, 608.2c). Each type word is read through the spell's own words
/// (CR 612), so a text-changing effect on the spell changes which types count; a permanent's types are read as they are now.
fn controls_a_planeswalker_or_listed_type(q: &dyn Query, player: PlayerId, spell: ObjectId) -> bool {
    let words = q.words(spell);
    let listed = [
        words.subtype(Subtype::Cleric),
        words.subtype(Subtype::Druid),
        words.subtype(Subtype::Shaman),
        words.subtype(Subtype::Warlock),
        words.subtype(Subtype::Wizard),
    ];
    q.permanents_of(player).into_iter().any(|id| {
        let chars = q.chars(id);
        chars.is(CardType::Planeswalker) || listed.iter().any(|&s| chars.has_subtype(s))
    })
}

/// "When you cast this spell, copy it if you control a planeswalker, Cleric, Druid, Shaman, Warlock, or Wizard." (CR 603.2,
/// 707.10): the trigger is about the spell itself, so its copy is made from `item.object`, without new targets (CR 707.10c).
fn copy_it_if_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if controls_a_planeswalker_or_listed_type(g, item.controller, item.object) {
        g.copy_spell(item.object, item.controller, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CAST_THIS_SPELL,
        copy_it_if_you_control,
        "When you cast this spell, copy it if you control a planeswalker, Cleric, Druid, Shaman, Warlock, or Wizard.",
    )],
    spell: spell(&[], effects::scry_then_draw::<1>),
    ..oracle::MENTORS_GUIDANCE
};
