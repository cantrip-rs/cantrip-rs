use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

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
        triggered(when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_about_it), its_caster_flips_for_the_spell,
            "Whenever a player casts a spell, that player flips a coin. If they lose the flip, counter that spell."),
    ],
    ..oracle::PLANAR_CHAOS
};
