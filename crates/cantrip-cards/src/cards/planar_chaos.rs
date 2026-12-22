use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// The spell, and the player who cast it, are fixed as it is cast (CR 603.2).
fn a_player_casts_a_spell(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    Some(Fired { subject: Target::Object(*spell), data: [u32::from(player.0), u32::MAX] })
}

/// "That player flips a coin": they win or lose it (CR 705.2), and the spell is countered if they lose (CR 701.6a).
fn its_caster_flips_for_the_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let won = g.flip_coin(PlayerId(item.data[0] as u8));
    g.end_sentence();
    if !won {
        g.counter(spell);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::flip_or_sacrifice_this, "At the beginning of your upkeep, flip a coin. If you lose the flip, sacrifice this enchantment."),
        triggered(when_asked(EventMask::SPELL_CAST, a_player_casts_a_spell), its_caster_flips_for_the_spell,
            "Whenever a player casts a spell, that player flips a coin. If they lose the flip, counter that spell."),
    ],
    ..oracle::PLANAR_CHAOS
};
