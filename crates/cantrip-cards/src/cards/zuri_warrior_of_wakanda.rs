use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you cast an artifact spell with mana value 4 or greater" (CR 603.2, 202.3): the spell's mana value as it is on
/// the stack, the X chosen for it counted (CR 202.3e).
fn you_cast_an_artifact_spell_with_mana_value_four_or_greater(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).is(CardType::Artifact) && q.mana_value(*spell) >= 4 =>
        {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_an_artifact_spell_with_mana_value_four_or_greater),
        effects::plus_one_counter_on_each_creature_you_control,
        "Whenever you cast an artifact spell with mana value 4 or greater, put a +1/+1 counter on each creature you control.",
    )],
    ..oracle::ZURI_WARRIOR_OF_WAKANDA
};
