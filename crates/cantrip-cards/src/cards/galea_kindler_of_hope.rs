use cantrip_api::*;
use cantrip_mechanics::{attach, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Aura and Equipment spells" (CR 205.3, 612.2): the card on top of the library as the spell it would be, the types read through the
/// words of this text.
fn aura_or_equipment_spell(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    let words = q.words(asker.source);
    let chars = q.chars(card);
    chars.has_subtype(words.subtype(Subtype::Aura)) || chars.has_subtype(words.subtype(Subtype::Equipment))
}

/// "When you cast an Equipment spell this way" (CR 601.2i, 603.2): the spell is the trigger's subject, and it was this Galea that let it
/// be cast from the library.
fn you_cast_an_equipment_spell_this_way(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    let equipment = q.words(me.source).subtype(Subtype::Equipment);
    let this_way = history::cast_of(q, *spell).and_then(|cast| cast.granted_by()).is_some_and(|by| by.object == me.source);
    if *player == me.controller && q.chars(*spell).has_subtype(equipment) && this_way { Fired::about(Target::Object(*spell)) } else { None }
}

/// "It gains "When this Equipment enters, attach it to target creature you control."" (CR 611.2a, 400.7a): the spell has the ability,
/// and so does the permanent it becomes, whether or not Galea is still there.
fn it_gains_attach_when_it_enters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    g.add_effect(item.object, spell, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(aura_or_equipment_spell, None)],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_an_equipment_spell_this_way),
        it_gains_attach_when_it_enters,
        "When you cast an Equipment spell this way, it gains \"When this Equipment enters, attach it to target creature you control.\"",
    )],
    delayed: &[triggered(triggers::THIS_ENTERS, attach::attach_to_target, "When this Equipment enters, attach it to target creature you control.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::GALEA_KINDLER_OF_HOPE
};
