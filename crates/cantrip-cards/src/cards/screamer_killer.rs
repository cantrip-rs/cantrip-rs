use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell with mana value 5 or greater" (CR 603.2, 601.2i, 202.3): a creature spell its controller
/// casts, judged as it is on the stack - the X chosen for it counts (CR 202.3e). Its own cast does not trigger it, as it is not yet
/// on the battlefield when it is cast.
fn you_cast_a_creature_spell_with_mana_value_5_or_greater(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).is(CardType::Creature) && q.mana_value(*spell) >= 5 =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_with_mana_value_5_or_greater),
        effects::damage_first_target::<5>,
        "Bio-Plasmic Scream \u{2014} Whenever you cast a creature spell with mana value 5 or greater, this creature deals 5 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::SCREAMER_KILLER
};
