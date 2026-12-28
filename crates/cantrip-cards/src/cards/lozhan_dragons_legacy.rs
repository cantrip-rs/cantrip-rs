use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever you cast an Adventure or Dragon spell" (CR 603.2, 715.3, 205.3), about the spell. Only the Adventure half of a
/// card is an Adventure spell; its permanent spell is not (the ruling), and counts only if it is a Dragon. Dragon is a word of
/// this card's text (CR 612.2). A spell that is both triggers once.
fn adventure_or_dragon_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller
                && (q.chars(*spell).has_subtype(Subtype::Adventure)
                    || q.chars(*spell).has_subtype(q.words(me.source).subtype(Subtype::Dragon))) =>
        {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "Any target that isn't a commander" (CR 115.4, 903.3): a player, or a creature, planeswalker or battle that is not a
/// commander.
fn any_target_that_isnt_a_commander(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ANY.filter)(q, asker, t) && !matches!(t, Target::Object(id) if q.obj(id).commander)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, adventure_or_dragon_spell_you_cast),
        effects::damage_first_target_equal_to_the_spells_mana_value,
        "Whenever you cast an Adventure or Dragon spell, Lozhan deals damage equal to that spell's mana value to any target that isn't a commander.",
    )
    .targets(&[target(any_target_that_isnt_a_commander)])],
    ..oracle::LOZHAN_DRAGONS_LEGACY
};
