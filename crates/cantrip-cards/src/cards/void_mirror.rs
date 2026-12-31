use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a player casts a spell, if no colored mana was spent to cast it" (CR 603.2, 603.4, 601.2h, 105.2): any player's,
/// the controller's too. Colored mana spent on any part of the payment counts, a generic cost's too; colorless mana is not
/// colored; a spell copied onto the stack was not cast. What was spent is settled as the spell is cast.
fn a_player_casts_a_spell_without_colored_mana(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, .. } = *event else { return None };
    let spent = q.obj(spell).spent;
    let colored = [Mana::W, Mana::U, Mana::B, Mana::R, Mana::G].iter().any(|&mana| spent.get(mana) > 0);
    if colored { None } else { Fired::about(Target::Object(spell)) }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_casts_a_spell_without_colored_mana),
        effects::counter_subject_spell,
        "Whenever a player casts a spell, if no colored mana was spent to cast it, counter that spell.",
    )],
    ..oracle::VOID_MIRROR
};
