use cantrip_api::*;
use cantrip_mechanics::same_name;
use cantrip_oracle as oracle;

/// "Whenever a player casts a spell" (CR 603.2, 601.2i): any player's cast. The ability is about the spell, and `data[0]` keeps who
/// cast it, who is "that player" even if someone else has gained control of the spell since.
fn a_player_casts_a_spell(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } => Some(Fired { subject: Target::Object(*spell), data: [player.0 as u32, 0] }),
        _ => None,
    }
}

/// "That player gains X life, where X is the number of cards in all graveyards with the same name as that spell" (CR 119.3, 201.2,
/// 608.2h): counted as the ability resolves. A spell that has left the stack is named as it last was there, and if it was countered
/// its own card is one of those in a graveyard.
fn that_player_gains_life_for_same_named_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let count = g.state().apnap().flat_map(|player| g.graveyard_of(player)).filter(|&card| same_name(g, card, spell)).count();
    g.gain_life(PlayerId(item.data[0] as u8), count as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_casts_a_spell),
        that_player_gains_life_for_same_named_cards,
        "Whenever a player casts a spell, that player gains X life, where X is the number of cards in all graveyards with the same name as that spell.",
    )],
    ..oracle::AVEN_SHRINE
};
