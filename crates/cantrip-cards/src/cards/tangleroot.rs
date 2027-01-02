use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever a player casts a creature spell" (CR 603.2, 601.2i): any player's, read as it stands on the stack, about the
/// player who cast it ("that player").
fn a_player_casts_a_creature_spell(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, .. } if triggers::player_casts_spell_of_type(q, event, CardType::Creature).is_some() => {
            Fired::about(Target::Player(*player))
        }
        _ => None,
    }
}

/// "That player adds {G}." (CR 106.4) The triggered ability uses the stack: casting a spell is no mana being added, so it is
/// not a mana ability (CR 605.1b). It is mandatory (the ruling); unspent mana empties with the step (CR 500.5).
fn that_player_adds_a_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(who) = item.subject.player() {
        g.add_mana(who, Mana::G, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, a_player_casts_a_creature_spell),
        that_player_adds_a_green,
        "Whenever a player casts a creature spell, that player adds {G}.",
    )
    .produces_mana()],
    ..oracle::TANGLEROOT
};
