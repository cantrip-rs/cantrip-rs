use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell from exile" (CR 601.2a, 603.2), about that spell: the spell is the trigger's subject, so its mana value
/// is the damage (`effects::damage_first_target_equal_to_the_spells_mana_value`).
fn you_cast_a_spell_from_exile_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_cast_a_spell_from_exile(q, me, event)?;
    match event {
        Event::SpellCast { spell, .. } => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_from_exile_about_it),
        effects::damage_first_target_equal_to_the_spells_mana_value,
        "Whenever you cast a spell from exile, this creature deals damage equal to that spell's mana value to target opponent.",
    )
    .targets(&[targets::OPPONENT])],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Whenever you cast a spell from exile, this creature deals damage equal to that spell's mana value to target opponent.\"",
    )],
    ..oracle::PASSIONATE_ARCHAEOLOGIST
};
